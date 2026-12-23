//! Negamax with alpha-beta pruning and principal-variation tracking.
//!
//! Score convention: centipawns from the side-to-move's perspective at each
//! node (matching `titan_eval::evaluate`). Checkmate scores are encoded as
//! `SCORE_MATE - ply` for the mated side, so faster mates score higher and
//! slower mates are preferred when losing. Stalemate scores 0.
//!
//! The PV is kept in a triangular table inside [`Searcher`] (no allocation
//! per node). It is only snapshotted by the iterative-deepening driver after
//! a *completed* iteration, so a stopped search can never leak a partial PV.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Clock: native `std::time::Instant`; on wasm32 an Instant replacement
/// based on `performance.now()` (std Instant panics there — M4 finding).
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use titan_core::{generate_legal, Move, Position};

use crate::ordering::order_moves;
use crate::quiescence::qsearch;
use crate::TerminationReason;

/// Maximum supported search ply (root = 0). Depths beyond this are clamped.
pub const MAX_PLY: usize = 128;
/// Mate score base. A mate delivered at ply `p` scores `SCORE_MATE - p`
/// for the mating side.
pub const SCORE_MATE: i32 = 1_000_000;
/// Alpha/beta window infinity, safely above any reachable score.
pub const SCORE_INF: i32 = 2_000_000;

/// Per-search mutable context. Owned by the driver for the duration of one
/// `search()` call; never global, never shared between calls.
pub(crate) struct Searcher {
    pub(crate) max_nodes: u64,
    pub(crate) deadline: Option<Instant>,
    pub(crate) stopped: bool,
    pub(crate) stop_reason: Option<TerminationReason>,
    pub(crate) use_quiescence: bool,
    pub(crate) ordering: bool,
    pub(crate) nodes: u64,
    pub(crate) qnodes: u64,
    pub(crate) qnodes_in_check: u64,
    pub(crate) beta_cutoffs: u64,
    /// External cooperative-cancellation flag (UCI `stop`/`quit`): checked
    /// alongside the time-limit poll. `None` = no external stop.
    pub(crate) stop_flag: Option<Arc<AtomicBool>>,
    pv: Vec<Vec<Move>>,
    pv_len: Vec<usize>,
}

pub(crate) const TIME_CHECK_INTERVAL: u64 = 2048;

impl Searcher {
    pub(crate) fn new(
        max_nodes: u64,
        deadline: Option<Instant>,
        use_quiescence: bool,
        ordering: bool,
        stop_flag: Option<Arc<AtomicBool>>,
    ) -> Searcher {
        Searcher {
            max_nodes,
            deadline,
            stopped: false,
            stop_reason: None,
            use_quiescence,
            ordering,
            nodes: 0,
            qnodes: 0,
            qnodes_in_check: 0,
            beta_cutoffs: 0,
            stop_flag,
            pv: vec![Vec::new(); MAX_PLY],
            pv_len: vec![0; MAX_PLY],
        }
    }

    /// Count one node and enforce node/time limits. Sets `stopped` (with a
    /// reason) when a limit is hit; callers must unwind immediately and the
    /// driver discards the incomplete iteration.
    pub(crate) fn on_node(&mut self, quiescence: bool) {
        if quiescence {
            self.qnodes += 1;
        } else {
            self.nodes += 1;
        }
        if self.stopped {
            return;
        }
        let total = self.nodes + self.qnodes;
        if total >= self.max_nodes {
            self.stopped = true;
            self.stop_reason = Some(TerminationReason::NodeLimit);
        } else if total.is_multiple_of(TIME_CHECK_INTERVAL) {
            if self
                .stop_flag
                .as_ref()
                .is_some_and(|f| f.load(Ordering::Relaxed))
            {
                self.stopped = true;
                self.stop_reason = Some(TerminationReason::Stopped);
            } else if let Some(deadline) = self.deadline {
                if Instant::now() >= deadline {
                    self.stopped = true;
                    self.stop_reason = Some(TerminationReason::TimeLimit);
                }
            }
        }
    }

    pub(crate) fn pv_reset(&mut self, ply: usize) {
        if ply < MAX_PLY {
            self.pv_len[ply] = 0;
        }
    }

    /// Record `mv` at `ply`, followed by the child's PV line.
    pub(crate) fn pv_store(&mut self, ply: usize, mv: Move, child_ply: usize) {
        if ply >= MAX_PLY {
            return;
        }
        self.pv[ply].clear();
        self.pv[ply].push(mv);
        if child_ply < MAX_PLY {
            let n = self.pv_len[child_ply].min(self.pv[child_ply].len());
            let child_line: Vec<Move> = self.pv[child_ply][..n].to_vec();
            self.pv[ply].extend_from_slice(&child_line);
            self.pv_len[ply] = self.pv[ply].len();
        } else {
            self.pv_len[ply] = 1;
        }
    }

    /// Snapshot the PV line currently recorded at `ply`.
    pub(crate) fn pv_line(&self, ply: usize) -> Vec<Move> {
        if ply >= MAX_PLY {
            return Vec::new();
        }
        let n = self.pv_len[ply].min(self.pv[ply].len());
        self.pv[ply][..n].to_vec()
    }
}

/// Order `moves` if ordering is enabled (no-op otherwise).
pub(crate) fn maybe_order(s: &Searcher, pos: &Position, moves: &mut [Move]) {
    if s.ordering {
        order_moves(pos, moves);
    }
}

/// Negamax alpha-beta. Returns the fail-soft score from the side-to-move's
/// perspective. Legal moves are generated at every node (including depth 0)
/// so terminal positions are scored correctly at any remaining depth.
pub(crate) fn negamax(
    s: &mut Searcher,
    pos: &Position,
    depth: u32,
    mut alpha: i32,
    beta: i32,
    ply: usize,
) -> i32 {
    if ply >= MAX_PLY - 1 {
        return titan_eval::evaluate(pos);
    }
    s.on_node(false);
    if s.stopped {
        return 0;
    }

    let mut moves = generate_legal(pos);
    if moves.is_empty() {
        return terminal_score(pos, ply);
    }
    if depth == 0 {
        return if s.use_quiescence {
            qsearch(s, pos, alpha, beta, ply)
        } else {
            titan_eval::evaluate(pos)
        };
    }

    maybe_order(s, pos, &mut moves);
    s.pv_reset(ply);

    let mut best = -SCORE_INF;
    for mv in &moves {
        let child = pos.make_move(mv);
        let score = -negamax(s, &child, depth - 1, -beta, -alpha, ply + 1);
        if s.stopped {
            return best;
        }
        if score > best {
            best = score;
            if score > alpha {
                alpha = score;
                s.pv_store(ply, *mv, ply + 1);
                if alpha >= beta {
                    s.beta_cutoffs += 1;
                    break;
                }
            }
        }
    }
    best
}

/// Score of a position with no legal moves, for the side to move at `ply`.
pub(crate) fn terminal_score(pos: &Position, ply: usize) -> i32 {
    if pos.in_check(pos.side_to_move()) {
        -(SCORE_MATE - ply as i32)
    } else {
        0 // stalemate
    }
}
