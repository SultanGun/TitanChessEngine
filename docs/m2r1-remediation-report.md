# M2.R1 remediation report

Only confirmed defects were fixed. No search algorithm change was needed
(the anomaly is legitimate ordering/quiescence interaction, explained in
the audit report); no M0/M1 file was modified.

## Fixes

1. **Benchmark harness reproducibility** (`examples/search_bench.rs`):
   ordering-off Kiwipete/pos4 cells now carry a documented 2,000,000-node
   cap (column `completed`/`term` added so capped cells are visibly
   `0/NodeLimit`, never dressed up as completions). Full suite: ~10 s
   for 3 repetitions instead of ~26 min. Uncapped historical totals
   remain recorded in the M2/R1 reports.
2. **Quiescence attribution** (`alphabeta.rs`, `quiescence.rs`,
   `search.rs`): additive `SearchStats.qnodes_in_check` counter
   (subset of qnodes visited in check). No API breakage; existing
   equality/consistency tests unaffected.

## Regression tests added (`crates/titan-search/tests/audit_r1.rs`, 8 tests)

A1 perpetual-check termination under node cap · A2 ordering-off
explosion is quiescence-side (mechanism pinned: off burns >90% in
qnodes with nodes <10k, on finishes <cap/10 at d2 with best `e2a6`) ·
A3 stalemate-at-horizon sanity · A4 no stand-pat in check (mate at
depth 1 + mate-in-1 found) · A5 promotion in qsearch · A6 time-limit
promptness · A7 node limit exactness · A8 bare-kings safety.

Two of these tests initially contained hand-written FEN errors on my
side (wrong king square / wrong rank); the engine was correct in both
cases and the tests were fixed to assert the true facts.

## Verification (actually executed)

- `cargo fmt --all -- --check` → 0 (run in final gate below)
- `cargo clippy --workspace --all-targets -- -D warnings` → 0
- `cargo test --workspace` → 48 passed (21 core + 13 search + 6 tactics
  + 8 audit_r1), 0 failed
- `cargo build -p titan-wasm --target wasm32-unknown-unknown` → 0
- Benchmark: 3 full repetitions, deterministic columns bit-identical,
  wall ~10.1 s each (see reproduction report)

## Verdict

**PASS.** No critical correctness defects; quiescence terminates safely
under limits; anomaly explained and reproduced; M3 may proceed.
