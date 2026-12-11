//! Perft regression tests. Expected node counts are the well-known reference
//! values for these positions (chessprogramming.org "Perft Results"); they are
//! test expectations only — the engine counts nodes through its real move
//! generator, never returns a table lookup.

use titan_core::{parse_fen, perft};

fn check(fen: &str, expected: &[(u32, u64)]) {
    let pos = parse_fen(fen).unwrap_or_else(|e| panic!("bad test FEN {fen:?}: {e}"));
    for &(depth, nodes) in expected {
        assert_eq!(
            perft(&pos, depth),
            nodes,
            "perft({depth}) mismatch for {fen}"
        );
    }
}

#[test]
fn startpos_perft() {
    check(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &[(0, 1), (1, 20), (2, 400), (3, 8902), (4, 197281)],
    );
}

#[test]
fn kiwipete_perft() {
    // Dense middlegame: castling both sides/colours, pins, captures.
    check(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[(1, 48), (2, 2039), (3, 97862)],
    );
}

#[test]
fn position3_perft() {
    // En-passant pins and discovered checks.
    check(
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        &[(1, 14), (2, 191), (3, 2812), (4, 43238)],
    );
}

#[test]
fn position4_perft() {
    // Promotions and castling-rights edge cases.
    check(
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        &[(1, 6), (2, 264), (3, 9467)],
    );
}

#[test]
fn position5_perft() {
    check(
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        &[(1, 44), (2, 1486), (3, 62379)],
    );
}

#[test]
fn position6_perft() {
    check(
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        &[(1, 46), (2, 2079), (3, 89890)],
    );
}
