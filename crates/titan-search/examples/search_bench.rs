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

/// `(name, fen, depth, compare_ordering, label)`. Kiwipete depth-3 runs
/// ordering-on only: ordering-off Kiwipete at depth 3 did not finish inside
/// a 10-minute budget during development (quiescence check-evasion trees
/// without ordering explode combinatorially) — that fact is recorded in
/// docs/m2-benchmark-report.md rather than hidden. The ordering comparison
/// therefore uses depth 2 for Kiwipete.
///
/// M2.R1 changed the ordering-off cells to depth-capped searches with node
/// limits (900 s wall budget via the harness timeout): an uncapped
/// ordering-off Kiwipete/pos4 run takes ~17 min / ~9 min and blocks the
/// whole suite. With `max_nodes` caps, the off cells now terminate with
/// `NodeLimit` quickly and the printed columns stay honest (completed
/// depth 0, fallback move — the cap is hit inside iteration 1's qsearch).
/// Cap values are per-entry (`node_cap`, 0 = uncapped).
const SUITE: &[(&str, &str, u32, bool, &str, u64)] = &[
    (
        "startpos",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        4,
        true,
        "startpos",
        0,
    ),
    (
        "kiwipete",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        2,
        true,
        "kiwipete-d2",
        2_000_000,
    ),
    (
        "kiwipete-d3",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        3,
        false,
        "kiwipete-d3-on",
        0,
    ),
    (
        "pos3",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        4,
        true,
        "pos3",
        0,
    ),
    (
        "pos4",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        2,
        true,
        "pos4",
        2_000_000,
    ),
];

fn run(pos: &Position, depth: u32, ordering: bool, node_cap: u64) -> titan_search::SearchResult {
    search(
        pos,
        &SearchLimits {
            max_depth: depth,
            max_nodes: if node_cap == 0 { u64::MAX } else { node_cap },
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
        "position,depth,ordering,best,score,completed,term,nodes,qnodes,q_in_check,total,cutoffs,cutoff_ratio,elapsed_ms,nps,pv"
    )
    .unwrap();
    for (name, fen, depth, compare, _label, cap) in SUITE {
        let pos = parse_fen(fen).expect("suite FEN must parse");
        let modes: &[bool] = if *compare { &[true, false] } else { &[true] };
        for &ordering in modes {
            // Ordering-off cells use the suite node cap (see SUITE docs);
            // ordering-on cells with cap==0 are uncapped. A capped
            // ordering-on cell never binds in practice (its totals are far
            // below the cap), keeping runtime bounded without fake numbers.
            let r = run(&pos, *depth, ordering, *cap);
            let s = &r.stats;
            writeln!(
                out,
                "{},{},{},{},{},{:?},{:?},{},{},{},{},{},{:.4},{:.3},{:.0},{}",
                name,
                depth,
                if ordering { "on" } else { "off" },
                r.best_move.map_or_else(|| "-".to_string(), |m| m.to_uci()),
                r.score,
                r.completed_depth,
                r.termination,
                s.nodes,
                s.qnodes,
                s.qnodes_in_check,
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
