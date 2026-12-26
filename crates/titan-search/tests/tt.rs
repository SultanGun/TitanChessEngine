//! M6 transposition-table tests: equivalence, mate normalization, stats.

use titan_core::parse_fen;
use titan_search::transposition::{from_tt_score, to_tt_score, Bound, TranspositionTable};
use titan_search::{search, SearchLimits, SCORE_MATE};

fn pos(fen: &str) -> titan_core::Position {
    parse_fen(fen).unwrap()
}

#[test]
fn tt_on_matches_tt_off_scores_and_moves() {
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "6k1/5ppp/8/8/8/8/8/R6K w - - 0 1",
    ];
    for fen in fens {
        let p = pos(fen);
        for depth in [1u32, 2, 3] {
            let off = search(
                &p,
                &SearchLimits {
                    max_depth: depth,
                    tt_entries: 0,
                    ..SearchLimits::new()
                },
            );
            let on = search(
                &p,
                &SearchLimits {
                    max_depth: depth,
                    tt_entries: 1 << 16,
                    ..SearchLimits::new()
                },
            );
            assert_eq!(on.score, off.score, "score fen={fen} d={depth}");
            assert_eq!(on.best_move, off.best_move, "move fen={fen} d={depth}");
            assert_eq!(on.completed_depth, depth);
            if depth >= 2 {
                assert!(on.stats.tt_probes > 0, "fen={fen} depth={depth}");
            }
            assert!(on.stats.tt_hits <= on.stats.tt_probes);
            assert!(
                on.stats.tt_cutoffs <= on.stats.tt_hits
                    || on.stats.tt_cutoffs <= on.stats.tt_probes
            );
            assert!((0.0..=1.0).contains(&on.stats.tt_occupancy));
        }
    }
}

#[test]
fn tt_mate_score_normalization_roundtrip() {
    for ply in [0i32, 1, 5, 40, 100] {
        let mate_for = SCORE_MATE - 7; // mate in 7 plies from a node at ply 0
        let stored = to_tt_score(mate_for, ply);
        assert_eq!(from_tt_score(stored, ply), mate_for, "ply={ply}");
        let mate_against = -(SCORE_MATE - 9);
        assert_eq!(
            from_tt_score(to_tt_score(mate_against, ply), ply),
            mate_against
        );
    }
    // Non-mate scores untouched.
    assert_eq!(to_tt_score(250, 3), 250);
    assert_eq!(from_tt_score(-250, 3), -250);
}

#[test]
fn tt_mate_in_one_consistent_across_repetition() {
    let p = pos("6k1/5ppp/8/8/8/8/8/R6K w - - 0 1");
    let r1 = search(
        &p,
        &SearchLimits {
            max_depth: 2,
            tt_entries: 1 << 16,
            ..SearchLimits::new()
        },
    );
    assert_eq!(r1.score, SCORE_MATE - 1);
    assert_eq!(r1.best_move.unwrap().to_uci(), "a1a8");
    // Second identical search in the same call sequence (fresh TT per call,
    // but iterative deepening inside reuses entries at deeper plies).
    let r2 = search(
        &p,
        &SearchLimits {
            max_depth: 3,
            tt_entries: 1 << 16,
            ..SearchLimits::new()
        },
    );
    assert_eq!(r2.score, SCORE_MATE - 1);
    assert_eq!(r2.best_move.unwrap().to_uci(), "a1a8");
}

#[test]
fn tt_probe_requires_full_key_match() {
    let mut tt = TranspositionTable::new(1 << 10);
    let p = pos("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let key = p.zobrist_key();
    tt.store(key, 3, Bound::Exact, 42, None, 0);
    assert!(tt.probe(key).is_some());
    assert!(tt.probe(key ^ 0xFF).is_none());
    let other = pos("rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2");
    assert!(tt.probe(other.zobrist_key()).is_none());
}

#[test]
fn tt_reduces_nodes_on_repetitive_position() {
    // Kiwipete depth 3: TT should not increase total nodes vs TT off.
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let off = search(
        &p,
        &SearchLimits {
            max_depth: 3,
            tt_entries: 0,
            ..SearchLimits::new()
        },
    );
    let on = search(
        &p,
        &SearchLimits {
            max_depth: 3,
            tt_entries: 1 << 20,
            ..SearchLimits::new()
        },
    );
    assert_eq!(on.score, off.score);
    assert!(
        on.stats.total_nodes() <= off.stats.total_nodes(),
        "TT on {} > off {}",
        on.stats.total_nodes(),
        off.stats.total_nodes()
    );
    assert!(
        on.stats.tt_hits > 0,
        "expected TT hits, probes={} hits={}",
        on.stats.tt_probes,
        on.stats.tt_hits
    );
}
