//! Fixed-suite search benchmark (release mode):
//!   cargo run --release -p titan-search --example search_bench
//!
//! For each position/depth it searches once with move ordering enabled and
//! once disabled under identical limits (fixed depth, quiescence on, no
//! node/time caps), then prints raw counters. Node counts are deterministic;
//! wall times are machine-specific — see docs/m2-benchmark-report.md.

use std::io::Write;

use titan_core::{parse_fen, Position};
use titan_search::{search, SearchLimits};

/// `(name, fen, depth, compare_ordering)`. Kiwipete depth-3 runs
/// ordering-on only: ordering-off Kiwipete at depth 3 did not finish inside
/// a 10-minute budget during development (quiescence check-evasion trees
/// without ordering explode combinatorially) — that fact is recorded in
/// docs/m2-benchmark-report.md rather than hidden. The ordering comparison
/// therefore uses depth 2 for Kiwipete.
const SUITE: &[(&str, &str, u32, bool)] = &[
    (
        "startpos",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        4,
        true,
    ),
    (
        "kiwipete",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        2,
        true,
    ),
    (
        "kiwipete-d3",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        3,
        false,
    ),
    ("pos3", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, true),
    (
        "pos4",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        2,
        true,
    ),
];

fn run(pos: &Position, depth: u32, ordering: bool) -> titan_search::SearchResult {
    search(
        pos,
        &SearchLimits {
            max_depth: depth,
            ordering,
            ..SearchLimits::new()
        },
    )
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    writeln!(
        out,
        "position,depth,ordering,best,score,nodes,qnodes,total,cutoffs,cutoff_ratio,elapsed_ms,nps,pv"
    )
    .unwrap();
    for (name, fen, depth, compare) in SUITE {
        let pos = parse_fen(fen).expect("suite FEN must parse");
        let modes: &[bool] = if *compare { &[true, false] } else { &[true] };
        for &ordering in modes {
            let r = run(&pos, *depth, ordering);
            let s = &r.stats;
            writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{:.4},{:.3},{:.0},{}",
                name,
                depth,
                if ordering { "on" } else { "off" },
                r.best_move.map_or_else(|| "-".to_string(), |m| m.to_uci()),
                r.score,
                s.nodes,
                s.qnodes,
                s.total_nodes(),
                s.beta_cutoffs,
                s.cutoff_ratio(),
                s.elapsed.as_secs_f64() * 1000.0,
                s.nodes_per_second(),
                r.pv_uci()
            )
            .unwrap();
            out.flush().unwrap();
        }
    }
}
