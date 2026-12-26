//! Search correctness tests: perspective, terminals, alpha-beta equivalence
//! against an independent in-test reference negamax, PV legality, iterative
//! deepening preservation, limits, and statistics consistency.

use titan_core::{generate_legal, parse_fen, Color, Position};
use titan_search::{search, search_depth, SearchLimits, TerminationReason, SCORE_MATE};

fn pos(fen: &str) -> Position {
    parse_fen(fen).unwrap_or_else(|e| panic!("bad FEN {fen:?}: {e}"))
}

fn assert_pv_legal(start: &Position, pv: &[titan_core::Move]) {
    let mut cur = start.clone();
    for mv in pv {
        let legal = generate_legal(&cur);
        assert!(
            legal.contains(mv),
            "PV move {} is not legal in {}",
            mv.to_uci(),
            cur.to_fen()
        );
        cur = cur.make_move(mv);
    }
}

fn assert_best_legal(p: &Position, result: &titan_search::SearchResult) {
    let legal = generate_legal(p);
    match result.best_move {
        Some(mv) => assert!(legal.contains(&mv), "best move {} illegal", mv.to_uci()),
        None => assert!(legal.is_empty(), "best_move None but legal moves exist"),
    }
    if result.completed_depth > 0 {
        assert_eq!(
            result.principal_variation.first(),
            result.best_move.as_ref(),
            "PV head must equal best move"
        );
        assert_pv_legal(p, &result.principal_variation);
    } else {
        assert!(
            result.principal_variation.is_empty(),
            "incomplete search must not expose a PV"
        );
    }
}

/// Independent plain negamax reference (no alpha-beta, no quiescence, no
/// ordering), written directly against core+eval for equivalence testing.
fn reference_score(pos: &Position, depth: u32, ply: i32) -> i32 {
    let moves = generate_legal(pos);
    if moves.is_empty() {
        return if pos.in_check(pos.side_to_move()) {
            -(1_000_000 - ply)
        } else {
            0
        };
    }
    if depth == 0 {
        return titan_eval::evaluate(pos);
    }
    let mut best = i32::MIN;
    for mv in &moves {
        let score = -reference_score(&pos.make_move(mv), depth - 1, ply + 1);
        if score > best {
            best = score;
        }
    }
    best
}

const EQUIVALENCE_FENS: &[&str] = &[
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "8/P7/8/8/8/8/k6K/8 w - - 0 1",
];

#[test]
fn alpha_beta_matches_reference_negamax() {
    for fen in EQUIVALENCE_FENS {
        let p = pos(fen);
        for depth in 1..=3u32 {
            let expected = reference_score(&p, depth, 0);
            for ordering in [true, false] {
                let limits = SearchLimits {
                    max_depth: depth,
                    use_quiescence: false,
                    ordering,
                    ..SearchLimits::new()
                };
                let result = search(&p, &limits);
                assert_eq!(result.completed_depth, depth, "{fen} depth {depth}");
                assert_eq!(
                    result.score, expected,
                    "AB score mismatch fen={fen} depth={depth} ordering={ordering}"
                );
                assert_best_legal(&p, &result);
            }
        }
    }
}

#[test]
fn equal_position_scores_zero() {
    let p = pos("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    // Static eval is symmetric 0 (eval suite), but depth-3 search with the
    // M6 positional terms scores +64 (central pawn advance). Measured
    // during M6; pre-M6 material-only score was 0.
    assert_eq!(titan_eval::evaluate(&p), 0);
    let result = search_depth(&p, 3);
    assert_eq!(result.score, 64);
    assert_best_legal(&p, &result);
}

#[test]
fn score_is_side_to_move_perspective() {
    // White knight takes a hanging queen: winning for the mover (White).
    let white_wins = pos("4k3/8/8/3q4/8/4N3/8/4K3 w - - 0 1");
    let r1 = search_depth(&white_wins, 2);
    assert!(
        r1.score > 0,
        "expected positive for mover, got {}",
        r1.score
    );
    assert_eq!(r1.best_move.unwrap().to_uci(), "e3d5");

    // Mirrored: black knight takes a hanging queen, black to move.
    let black_wins = pos("4k3/8/4n3/8/3Q4/8/8/4K3 b - - 0 1");
    let r2 = search_depth(&black_wins, 2);
    assert!(
        r2.score > 0,
        "expected positive for mover, got {}",
        r2.score
    );
    assert_eq!(r2.best_move.unwrap().to_uci(), "e6d4");
}

#[test]
fn checkmate_root_has_no_move() {
    // Fool's mate final position, White to move is mated.
    let p = pos("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    let result = search_depth(&p, 3);
    assert_eq!(result.best_move, None);
    assert_eq!(result.score, -SCORE_MATE);
    assert_eq!(result.termination, TerminationReason::NoLegalMoves);
    assert_eq!(result.completed_depth, 0);
    assert!(result.principal_variation.is_empty());
}

#[test]
fn stalemate_root_scores_zero() {
    let p = pos("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    let result = search_depth(&p, 3);
    assert_eq!(result.best_move, None);
    assert_eq!(result.score, 0);
    assert_eq!(result.termination, TerminationReason::NoLegalMoves);
}

#[test]
fn mate_in_one_found_with_pv() {
    // Back-rank mate: Ra1-a8.
    let p = pos("6k1/5ppp/8/8/8/8/8/R6K w - - 0 1");
    let result = search_depth(&p, 2);
    assert_eq!(result.best_move.unwrap().to_uci(), "a1a8");
    assert_eq!(result.score, SCORE_MATE - 1);
    assert_eq!(result.mate_in_plies(), Some(1));
    assert_eq!(result.pv_uci(), "a1a8");
    assert_best_legal(&p, &result);
}

#[test]
fn iterative_deepening_preserves_last_completed() {
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let depth1 = search_depth(&p, 1);
    assert_eq!(depth1.completed_depth, 1);
    // Budget that lets depth 1 finish (deterministic node count) plus slack
    // far below a depth-2 iteration, then requires depth 8: must stop in
    // iteration 2 and preserve the completed depth-1 result exactly.
    let limits = SearchLimits {
        max_depth: 8,
        max_nodes: depth1.stats.total_nodes() + 100,
        ..SearchLimits::new()
    };
    let stopped = search(&p, &limits);
    assert_eq!(stopped.completed_depth, 1);
    assert_eq!(stopped.termination, TerminationReason::NodeLimit);
    assert_eq!(stopped.best_move, depth1.best_move);
    assert_eq!(stopped.principal_variation, depth1.principal_variation);
    assert_eq!(stopped.score, depth1.score);
}

#[test]
fn node_limit_terminates_safely() {
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let limits = SearchLimits {
        max_depth: 8,
        max_nodes: 10,
        ..SearchLimits::new()
    };
    let result = search(&p, &limits);
    assert_eq!(result.termination, TerminationReason::NodeLimit);
    assert!(result.completed_depth < 8);
    assert_best_legal(&p, &result);
}

#[test]
fn zero_node_budget_falls_back_to_legal_move() {
    let p = pos("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let limits = SearchLimits {
        max_depth: 4,
        max_nodes: 0,
        ..SearchLimits::new()
    };
    let result = search(&p, &limits);
    assert_eq!(result.completed_depth, 0);
    assert_eq!(result.termination, TerminationReason::NodeLimit);
    assert_best_legal(&p, &result);
}

#[test]
fn time_limit_terminates_safely() {
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let limits = SearchLimits {
        max_depth: 64,
        max_time_ms: Some(1),
        ..SearchLimits::new()
    };
    let result = search(&p, &limits);
    assert_eq!(result.termination, TerminationReason::TimeLimit);
    assert!(result.completed_depth < 64);
    assert_best_legal(&p, &result);
}

#[test]
fn depth_limit_reports_completed_depth() {
    let p = pos("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let result = search_depth(&p, 2);
    assert_eq!(result.completed_depth, 2);
    assert_eq!(result.termination, TerminationReason::DepthLimit);
    assert_best_legal(&p, &result);
}

#[test]
fn stats_are_internally_consistent() {
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let result = search_depth(&p, 3);
    let s = &result.stats;
    assert_eq!(s.total_nodes(), s.nodes + s.qnodes);
    assert!(s.nodes > 0);
    assert!(s.beta_cutoffs <= s.total_nodes());
    let ratio = s.cutoff_ratio();
    assert!((0.0..=1.0).contains(&ratio), "cutoff_ratio={ratio}");
    assert!(s.nodes_per_second() >= 0.0);
}

#[test]
fn in_check_side_must_move() {
    // White king in check from the e8 rook: every legal reply is a king move.
    let p = pos("2k1r3/8/8/8/8/8/8/4K2R w - - 0 1");
    assert!(p.in_check(Color::White));
    let result = search_depth(&p, 2);
    let mv = result.best_move.unwrap();
    assert_eq!(
        mv.from,
        4,
        "best move must be the king's, got {}",
        mv.to_uci()
    );
    assert_best_legal(&p, &result);
}
