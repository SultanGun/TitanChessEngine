//! M6 A/B benchmark: TT on vs off, identical positions/limits.
//! cargo run --release -p titan-search --example tt_bench
use std::time::Instant;

use titan_core::parse_fen;
use titan_search::{search, SearchLimits};

const SUITE: &[(&str, &str, u32)] = &[
    (
        "kiwipete-d4",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        4,
    ),
    (
        "startpos-d5",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        5,
    ),
    ("pos3-d5", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 5),
];

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    println!("pos,depth,tt,best,score,nodes,qnodes,total,probes,hits,cutoffs,occ,eval_calls,ms_median,nps_median");
    for (name, fen, depth) in SUITE {
        let pos = parse_fen(fen).unwrap();
        for tt in [0usize, 1 << 20] {
            let mut times = Vec::new();
            let mut last = None;
            for _ in 0..3 {
                let t = Instant::now();
                let r = search(
                    &pos,
                    &SearchLimits {
                        max_depth: *depth,
                        tt_entries: tt,
                        ..SearchLimits::new()
                    },
                );
                times.push(t.elapsed().as_secs_f64() * 1000.0);
                last = Some(r);
            }
            let r = last.unwrap();
            let s = &r.stats;
            let ms = median(times.clone());
            let nps = if ms > 0.0 {
                s.total_nodes() as f64 * 1000.0 / ms
            } else {
                0.0
            };
            let best = r.best_move.map_or_else(|| "-".to_string(), |m| m.to_uci());
            println!(
                "{},{},{},{},{},{},{},{},{},{},{},{:.4},{},{:.1},{:.0}",
                name,
                depth,
                if tt == 0 { "off" } else { "on" },
                best,
                r.score,
                s.nodes,
                s.qnodes,
                s.total_nodes(),
                s.tt_probes,
                s.tt_hits,
                s.tt_cutoffs,
                s.tt_occupancy,
                s.eval_calls,
                ms,
                nps
            );
        }
    }
}
