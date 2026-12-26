//! Search driver: iterative deepening over negamax alpha-beta, plus the
//! public search API types.
//!
//! Semantics (see `docs/m2-search-design.md` for the full contract):
//! - Scores are centipawns from the root side-to-move's perspective.
//! - Iterative deepening searches depth 1, 2, 3, …; only *completed*
//!   iterations update the reported result. A stopped iteration is
//!   discarded entirely (its PV is never exposed).
//! - If no iteration completes (e.g. `max_nodes = 0`), `completed_depth`
//!   is 0, the PV is empty, the score is the static evaluation, and the
//!   best move falls back to the first legal move in movegen order
//!   (MVV-LVA order when ordering is enabled). The move is always legal.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use titan_core::{generate_legal, Color, Move, Position};

use crate::alphabeta::{negamax, Searcher, MAX_PLY, SCORE_INF, SCORE_MATE};
use crate::ordering::{order_moves, order_moves_with_first};

/// Why a search stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminationReason {
    /// `max_depth` iterations completed.
    DepthLimit,
    /// Node budget (`max_nodes`, counting main + quiescence nodes) hit.
    NodeLimit,
    /// Wall-clock deadline (`max_time_ms`) hit. Polled every
    /// [`crate::alphabeta::TIME_CHECK_INTERVAL`] nodes, so termination can
    /// overshoot the deadline by at most one check interval of work.
    TimeLimit,
    /// The root position has no legal moves (checkmate or stalemate).
    NoLegalMoves,
    /// Externally requested stop (UCI `stop`/`quit`, M3): the cooperative
    /// `stop_flag` passed to [`search_with_hook`] was set. Checked on the
    /// same 2048-node poll as the time limit.
    Stopped,
}

/// Hard limits for one [`search`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchLimits {
    /// Maximum iterative-deepening depth (plies). Clamped to `MAX_PLY - 2`.
    /// `0` means: run no iteration (fallback move, `completed_depth == 0`).
    pub max_depth: u32,
    /// Maximum total nodes (main search + quiescence). `u64::MAX` = no cap.
    pub max_nodes: u64,
    /// Wall-clock budget in milliseconds. `None` = no deadline.
    pub max_time_ms: Option<u64>,
    /// Resolve captures/promotions (and all evasions in check) past the
    /// nominal depth horizon.
    pub use_quiescence: bool,
    /// MVV-LVA-style ordering (root also tries the previous PV move first).
    /// `false` = raw move-generator order (baseline for benchmarks).
    pub ordering: bool,
    /// Transposition-table entries (power-of-two rounded up; 0 = disabled).
    /// Default 0 preserves pre-M6 deterministic behaviour for existing
    /// callers/tests; UCI/WASM production paths opt in.
    pub tt_entries: usize,
}

impl SearchLimits {
    pub const fn new() -> SearchLimits {
        SearchLimits {
            max_depth: (MAX_PLY - 2) as u32,
            max_nodes: u64::MAX,
            max_time_ms: None,
            use_quiescence: true,
            ordering: true,
            tt_entries: 0,
        }
    }

    /// Fixed-depth search with ordering + quiescence on, no node/time caps.
    pub const fn fixed_depth(depth: u32) -> SearchLimits {
        SearchLimits {
            max_depth: depth,
            ..SearchLimits::new()
        }
    }
}

impl Default for SearchLimits {
    fn default() -> SearchLimits {
        SearchLimits::new()
    }
}

/// Counters gathered during a search. `nodes` counts main-search nodes,
/// `qnodes` quiescence nodes; `beta_cutoffs` counts alpha>=beta cutoffs in
/// both. Invariant: `total_nodes() == nodes + qnodes`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SearchStats {
    pub nodes: u64,
    pub qnodes: u64,
    /// Subset of `qnodes` visited with the side to move in check (full
    /// evasion search, no stand-pat). Diagnostic for quiescence blow-ups:
    /// unordered in-check trees are the classic qsearch explosion shape.
    pub qnodes_in_check: u64,
    pub beta_cutoffs: u64,
    pub tt_probes: u64,
    pub tt_hits: u64,
    pub tt_cutoffs: u64,
    /// Fraction of TT slots occupied at end of search (0.0 when disabled).
    pub tt_occupancy: f64,
    pub eval_calls: u64,
    pub elapsed: Duration,
}

impl SearchStats {
    pub fn total_nodes(&self) -> u64 {
        self.nodes + self.qnodes
    }

    /// Beta cutoffs per visited node (main + quiescence), in `[0, 1]`:
    /// each visited node can produce at most one beta cutoff. 0.0 when no
    /// node was visited.
    pub fn cutoff_ratio(&self) -> f64 {
        let total = self.total_nodes();
        if total == 0 {
            0.0
        } else {
            self.beta_cutoffs as f64 / total as f64
        }
    }

    /// Total nodes per second of wall time (0.0 if no time was measured).
    pub fn nodes_per_second(&self) -> f64 {
        let secs = self.elapsed.as_secs_f64();
        if secs <= 0.0 {
            0.0
        } else {
            self.total_nodes() as f64 / secs
        }
    }
}

/// Result of a [`search`] call. `score` and the PV describe the last
/// *completed* iteration unless `completed_depth == 0` (see module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct SearchResult {
    /// Best legal move, or `None` iff the root has no legal moves.
    pub best_move: Option<Move>,
    /// Centipawns from the root side-to-move's perspective; mate scores use
    /// [`crate::alphabeta::SCORE_MATE`] encoding.
    pub score: i32,
    /// Principal variation of the last completed iteration (empty when
    /// `completed_depth == 0` or the root is terminal).
    pub principal_variation: Vec<Move>,
    /// Deepest fully completed iterative-deepening depth (plies).
    pub completed_depth: u32,
    pub termination: TerminationReason,
    pub stats: SearchStats,
}

impl SearchResult {
    /// If the score is a forced mate, the number of plies until mate under
    /// the principal variation (e.g. mate in 1 move = 1 ply → `Some(1)`).
    pub fn mate_in_plies(&self) -> Option<u32> {
        let mag = self.score.abs();
        if mag > SCORE_MATE - MAX_PLY as i32 {
            Some((SCORE_MATE - mag) as u32)
        } else {
            None
        }
    }

    /// PV in UCI notation joined by spaces (empty string when no PV).
    pub fn pv_uci(&self) -> String {
        self.principal_variation
            .iter()
            .map(|m| m.to_uci())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Snapshot delivered to the iteration callback after each **completed**
/// iterative-deepening iteration. Only completed iterations are reported —
/// a stopped iteration never produces a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IterationInfo {
    pub depth: u32,
    /// Score from the root side-to-move's perspective (UCI converts mate
    /// encoding at the protocol layer).
    pub score: i32,
    pub principal_variation: Vec<Move>,
    pub nodes: u64,
    pub qnodes: u64,
    pub elapsed: Duration,
}

/// Search `pos` under `limits`. Never panics on terminal roots; always
/// returns a legal best move when one exists.
pub fn search(pos: &Position, limits: &SearchLimits) -> SearchResult {
    search_with_hook::<fn(&IterationInfo)>(pos, limits, None, None)
}

/// [`search`] with cooperative external cancellation and a per-iteration
/// callback (M3/UCI; both optional, fully backward-compatible).
///
/// - `stop_flag`: when set, search stops at the next 2048-node poll with
///   [`TerminationReason::Stopped`], preserving the last completed
///   iteration exactly like a limit stop.
/// - `on_iteration`: invoked (on the searching thread) after each
///   completed iteration with an [`IterationInfo`] snapshot. Must be
///   cheap; UCI uses it to emit `info` lines. Never invoked for a
///   stopped/incomplete iteration.
pub fn search_with_hook<F>(
    pos: &Position,
    limits: &SearchLimits,
    stop_flag: Option<Arc<AtomicBool>>,
    mut on_iteration: Option<F>,
) -> SearchResult
where
    F: FnMut(&IterationInfo),
{
    let start = Instant::now();
    let root_moves = generate_legal(pos);
    if root_moves.is_empty() {
        let score = if pos.in_check(pos.side_to_move()) {
            -SCORE_MATE
        } else {
            0
        };
        return SearchResult {
            best_move: None,
            score,
            principal_variation: Vec::new(),
            completed_depth: 0,
            termination: TerminationReason::NoLegalMoves,
            stats: SearchStats {
                elapsed: start.elapsed(),
                ..SearchStats::default()
            },
        };
    }

    let deadline = limits
        .max_time_ms
        .map(|ms| start + Duration::from_millis(ms));
    let mut searcher = Searcher::new(
        limits.max_nodes,
        deadline,
        limits.use_quiescence,
        limits.ordering,
        stop_flag,
        limits.tt_entries,
    );

    let max_depth = limits.max_depth.min((MAX_PLY - 2) as u32);
    let mut completed_depth = 0u32;
    let mut best_score = titan_eval::evaluate(pos);
    let mut best_pv: Vec<Move> = Vec::new();
    let mut termination = TerminationReason::DepthLimit;

    for depth in 1..=max_depth {
        let prev_first = best_pv.first().copied();
        let (score, pv) = search_root(&mut searcher, pos, depth, prev_first, &root_moves);
        if searcher.stopped {
            termination = searcher.stop_reason.unwrap_or(TerminationReason::NodeLimit);
            break;
        }
        completed_depth = depth;
        best_score = score;
        best_pv = pv.clone();
        if let Some(cb) = on_iteration.as_mut() {
            cb(&IterationInfo {
                depth,
                score,
                principal_variation: pv,
                nodes: searcher.nodes,
                qnodes: searcher.qnodes,
                elapsed: start.elapsed(),
            });
        }
    }
    if completed_depth == 0 && max_depth == 0 {
        termination = TerminationReason::DepthLimit;
    }

    let best_move = if completed_depth > 0 {
        best_pv.first().copied()
    } else {
        // Fallback: first legal move (ordered if enabled). Always legal.
        let mut moves = root_moves.clone();
        if limits.ordering {
            order_moves(pos, &mut moves);
        }
        moves.first().copied()
    };

    SearchResult {
        best_move,
        score: best_score,
        principal_variation: if completed_depth > 0 {
            best_pv
        } else {
            Vec::new()
        },
        completed_depth,
        termination,
        stats: SearchStats {
            nodes: searcher.nodes,
            qnodes: searcher.qnodes,
            qnodes_in_check: searcher.qnodes_in_check,
            beta_cutoffs: searcher.beta_cutoffs,
            tt_probes: searcher.tt_probes,
            tt_hits: searcher.tt_hits,
            tt_cutoffs: searcher.tt_cutoffs,
            tt_occupancy: searcher.tt.as_ref().map_or(0.0, |t| t.occupancy()),
            eval_calls: searcher.eval_calls,
            elapsed: start.elapsed(),
        },
    }
}

/// One completed root search at exactly `depth` (full window). Returns the
/// root score and PV snapshot. If the searcher stops mid-iteration the
/// returned values are garbage and the caller must discard them.
fn search_root(
    s: &mut Searcher,
    pos: &Position,
    depth: u32,
    prev_first: Option<Move>,
    root_moves: &[Move],
) -> (i32, Vec<Move>) {
    let mut moves = root_moves.to_vec();
    if s.ordering {
        order_moves_with_first(pos, &mut moves, prev_first);
    } else if let Some(first) = prev_first {
        // Ordering disabled: keep generator order, but still honour the
        // previous PV move first? No — baseline mode must stay a true
        // no-ordering baseline for benchmarks.
        let _ = first;
    }
    s.pv_reset(0);
    let mut alpha = -SCORE_INF;
    let mut best = -SCORE_INF;
    for mv in &moves {
        let child = pos.make_move(mv);
        let score = -negamax(s, &child, depth - 1, -SCORE_INF, -alpha, 1);
        if s.stopped {
            return (best, s.pv_line(0));
        }
        if score > best {
            best = score;
            if score > alpha {
                alpha = score;
                s.pv_store(0, *mv, 1);
            }
        }
    }
    (best, s.pv_line(0))
}

/// Convenience: fixed-depth search (ordering + quiescence on, uncapped nodes/time).
pub fn search_depth(pos: &Position, depth: u32) -> SearchResult {
    search(pos, &SearchLimits::fixed_depth(depth))
}

/// Pick the legal move that leaves the best material balance for the side to
/// move after one ply (captures win material). Returns `None` when there are
/// no legal moves (checkmate or stalemate). Depth-1 plumbing helper used by
/// `titan-wasm`; prefer [`search_depth`] for real analysis.
pub fn greedy_best_move(pos: &Position) -> Option<Move> {
    let mut moves = generate_legal(pos);
    if moves.is_empty() {
        return None;
    }
    order_moves(pos, &mut moves);
    let us = pos.side_to_move();
    let mut best: Option<(Move, i32)> = None;
    for mv in moves {
        let next = pos.make_move(&mv);
        let score = titan_eval::evaluate_white(&next);
        let score = if us == Color::White { score } else { -score };
        if best.is_none_or(|(_, s)| score > s) {
            best = Some((mv, score));
        }
    }
    best.map(|(mv, _)| mv)
}
