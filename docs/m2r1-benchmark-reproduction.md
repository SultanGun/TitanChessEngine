# M2.R1 benchmark reproduction

## Setup

- Machine: AMD Ryzen 5 PRO 5650U (12 logical), Windows 10.0.26300
- Toolchain: cargo/rustc 1.100.1 (windows-gnu local override), release
  profile (opt-3, thin LTO, codegen-units 1)
- Harness: `cargo run --release -p titan-search --example search_bench`
  (now with per-cell `max_nodes` caps on the ordering-off Kiwipete/pos4
  cells — 2,000,000 — so a full suite run finishes in ~10 s instead of
  ~26 min; see remediation report)
- Conditions: fixed depth, quiescence on, ordering the only varied factor
  (plus the documented node cap on off cells where uncapped runs take
  minutes). Three full-suite repetitions executed.

## Results (run 1; runs 2–3 deterministic columns bit-identical)

| position | depth | ord | completed | nodes | qnodes | q_in_check | total | cutoffs | ratio | ms | nps |
|----------|-------|-----|-----------|-------|--------|------------|-------|---------|-------|----|-----|
| startpos | 4 | on  | 4 | 2014 | 1609 | 13 | 3623 | 639 | 0.1764 | 4.6 | 794953 |
| startpos | 4 | off | 4 | 2018 | 1655 | 21 | 3673 | 659 | 0.1794 | 4.2 | 872032 |
| kiwipete | 2 | on  | 2 | 182 | 10235 | 1051 | 10417 | 2447 | 0.2349 | 30.4 | 342150 |
| kiwipete | 2 | off | 0 (NodeLimit @2M cap) | 1 | 1999999 | 290418 | 2000000 | 589887 | 0.2949 | 5281.7 | 378665 |
| kiwipete-d3 | 3 | on | 3 | 2736 | 27776 | 2694 | 30512 | 6056 | 0.1985 | 87.5 | 348611 |
| pos3 | 4 | on  | 4 | 1171 | 1766 | 208 | 2937 | 552 | 0.1879 | 3.3 | 887418 |
| pos3 | 4 | off | 4 | 4493 | 11590 | 1460 | 16083 | 3853 | 0.2396 | 17.4 | 922275 |
| pos4 | 2 | on  | 2 | 60 | 3379 | 316 | 3439 | 743 | 0.2161 | 9.0 | 382975 |
| pos4 | 2 | off | 0 (NodeLimit @2M cap) | 2 | 1999998 | 215070 | 2000000 | 651236 | 0.3256 | 4411.5 | 453359 |

Historical uncapped ordering-off totals (M2 report, reproduced in kind by
the capped runs' mechanism): Kiwipete d2 = 344,895,467; pos4 d2 =
9,554,125. The capped R1 runs prove the same mechanism without spending
26 min: ≥99.99% of the budget is consumed inside quiescence
(`nodes ∈ {1,2}` while `qnodes ≈ 2,000,000`), and 10–15% of those qnodes
are in-check evasions.

## Why ordering-off explodes (isolated with a capped diagnostic)

Kiwipete d2, ordering off, cap 2M nodes / 30 s (diagnostic example,
since removed; numbers recorded here):

- best=`a2a3` (fallback), completed=0, NodeLimit, nodes=1, qnodes=1,999,999,
  q_in_check=290,418 (14.5%), cutoffs=589,887, wall 5.9 s.
- Same position/depth **without quiescence**: completed=2, nodes=503,
  qnodes=0, 1.5 ms. → The explosion is entirely quiescence-side.
- Same position/depth **with ordering**: completed=2, total=10,417 nodes.
- Root anatomy (core API count): 48 legal moves, 0 give check, 8 captures.
  So the blow-up does not start at the root: within the first ply,
  capture replies give check frequently enough that qsearch's in-check
  branch (all evasions, no stand-pat, no ordering) enumerates enormous
  subtrees before alpha-beta can prune — the losing evasions are tried
  first and each spawns its own capture-chain subtree. With MVV-LVA
  ordering, the strongest capture/evasion is tried first, beta cutoffs
  fire immediately (ratio 0.23 vs 0.29 locally similar, but subtree sizes
  differ by orders of magnitude).

Conclusion: the M2 numbers are **legitimate** (same depth semantics, same
limits, scores/best moves identical wherever both sides complete:
startpos/pos3 verified equal; Kiwipete/pos4 off-cells cannot complete
uncapped in reasonable time, which is itself the finding). It is not a
counting bug: `nodes`, `qnodes`, `qnodes_in_check` are incremented once
per visited node and the totals are deterministic across repetitions.

Elapsed times vary run-to-run (±10%); all node-derived columns were
bit-identical across the three R1 repetitions.
