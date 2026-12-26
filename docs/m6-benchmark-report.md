# M6 benchmark report

Method: `cargo run --release -p titan-search --example tt_bench`
(3 repetitions per cell, medians shown). Ryzen 5 PRO 5650U, rustc 1.100.1
gnu, release opt-3/thin-LTO. Identical positions/limits; only
`tt_entries` varies (0 vs 1<<20). All cells completed (DepthLimit).

| pos | depth | TT | best | score | total nodes | probes | hits | cutoffs | eval_calls | ms (median) | nps (median) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kiwipete | 4 | off | d5e6 | 123 | 160072 | 0 | 0 | 0 | 132266 | 1098.7 | 145687 |
| kiwipete | 4 | on | d5e6 | 123 | 124424 | 2627 | 698 | 509 | 102099 | 806.8 | 154215 |
| startpos | 5 | off | b1c3 | 9 | 2063507 | 0 | 0 | 0 | 1036796 | 6504.0 | 317267 |
| startpos | 5 | on | b1c3 | 9 | 970823 | 49072 | 12455 | 10468 | 483385 | 2712.0 | 357976 |
| pos3 | 5 | off | b4f4 | 59 | 46524 | 0 | 0 | 0 | 24605 | 101.2 | 459945 |
| pos3 | 5 | on | b4f4 | 59 | 16992 | 1272 | 338 | 82 | 9138 | 32.9 | 515880 |

Findings: TT reduces total nodes by 22% (Kiwipete d4), 53% (startpos d5),
63% (pos3 d5) with identical scores/best moves; median NPS rises in all
cells. No strength/Elo claim is made (no self-play match was run; the
eval change itself is not A/B strength-tested — unit/behavioural tests
only, by design).

Baseline comparison (pre-M6, material-only, from m6-baseline-benchmarks):
Kiwipete d3-on was 30512 nodes/125 ms; not directly comparable to the
depth-4 TT cells above — limits differ, stated for transparency.
