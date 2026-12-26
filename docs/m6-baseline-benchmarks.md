# M6 baseline benchmarks (pre-upgrade, recorded at audit)

Harness: existing `search_bench` example (release), Ryzen 5 PRO 5650U,
rustc 1.100.1 gnu. Deterministic columns; times single-run.

| position | depth | ord | best | score | nodes | qnodes | total | cutoffs | ms | nps |
|---|---|---|---|---|---|---|---|---|---|---|
| startpos | 4 | on | a2a3 | 0 | 2014 | 1609 | 3623 | 639 | 6.5 | 555837 |
| startpos | 4 | off | a2a3 | 0 | 2018 | 1655 | 3673 | 659 | 10.6 | 346493 |
| kiwipete-d3 | 3 | on | e2a6 | 10 | 2736 | 27776 | 30512 | 6056 | 125.4 | 243260 |
| pos3 | 4 | on | b4f4 | 100 | 1171 | 1766 | 2937 | 552 | 5.9 | 498261 |

Eval: material-only (startpos symmetry score 0, hanging-queen +900-scale
behaviour verified by M2 tactics incl. poisoned-pawn horizon regression).
No TT. These rows are the comparison baseline for m6-benchmark-report.md.
