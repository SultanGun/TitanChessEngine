# M2 implementation report — Search Engine Foundation

Baseline: `6559a7d` (M0+M1). Verdict: **PASS** (see criteria mapping below).

## What was implemented (all inside `titan-search`, no core changes)

- **Negamax alpha-beta** (`alphabeta.rs`): fail-soft, side-to-move score
  perspective, exact terminal handling (mate `-(SCORE_MATE-ply)` vs
  stalemate 0), legal generation at every node.
- **Quiescence** (`quiescence.rs`): captures/promotions with stand-pat only
  when not in check and a legal move exists; full evasion search in check
  (no stand-pat); ply-capped, limit-aware.
- **Iterative deepening** (`search.rs`): depths 1..max; only completed
  iterations update the result; stopped iterations discarded whole.
- **PV**: triangular table in a per-call `Searcher` (no globals, no
  allocation per node); PV head == best move; tested by legal replay.
- **Ordering**: existing MVV-LVA score + promotions, previous PV move
  first at root; `ordering=false` is a true generator-order baseline.
- **Limits**: depth, total nodes (main+qsearch), wall-clock deadline
  polled every 2048 nodes; `TerminationReason` distinguishes all exits;
  zero-budget fallback always returns a legal move.
- **Stats**: nodes / qnodes / beta cutoffs / elapsed / NPS / cutoff ratio.
- **Benchmark harness**: `examples/search_bench.rs` fixed suite,
  ordering on/off under identical limits (raw data in
  `m2-benchmark-report.md`).
- `greedy_best_move` kept byte-for-byte compatible for `titan-wasm`;
  `transposition.rs` remains a documented stub (TT deferred by design).

## Files

Created: `crates/titan-search/tests/{search,tactics}.rs`,
`crates/titan-search/examples/search_bench.rs`, `docs/m2-{initial-audit,
search-design,test-report,benchmark-report,implementation-report}.md`.
Modified: `crates/titan-search/src/{alphabeta,lib,ordering,quiescence,
search,time_manager,transposition}.rs`. No `titan-core`/`titan-eval`/
protocol/wasm/web changes; no M1 test or report touched; no new deps.

## Verification (actually executed, final state)

| Command | Exit | Result |
|---------|------|--------|
| `cargo fmt --all` + `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 0 warnings |
| `cargo test --workspace` | 0 | 40 passed (21 core + 13 search + 6 tactics), 0 failed |
| `cargo build -p titan-wasm --target wasm32-unknown-unknown` | 0 | builds |
| `cargo run --release -p titan-search --example search_bench` | 0 | table in benchmark report |

Example search output: Kiwipete d3 (ordering on) → best `e2a6`, score +10,
PV `e2a6 b4c3 b2c3`, 30,512 total nodes, ~305k nps on this machine.

## Acceptance criteria

1. Negamax correct — ✅ perspective/mate/stalemate tests.
2. Alpha-beta ≡ reference on shallow suite — ✅ exact equality, 5 FENs × d1–3 × ordering on/off.
3. Iterative deepening preserves completed results — ✅ dedicated test.
4. Quiescence in check + tactics — ✅ poisoned-pawn + mate tests.
5. PV legal only — ✅ replay-checked in every search test.
6. Limits terminate safely — ✅ node/time/zero-budget tests.
7. Stats consistent — ✅ asserted invariants.
8. Tactical regression — ✅ 6 independently-verified positions.
9. M1 regressions — ✅ 21/21 unchanged and passing.
10. fmt/clippy/tests — ✅ above.
11. Benchmarks reproducible/documented — ✅ deterministic node counts bit-identical across runs; timings flagged single-run.
12. No M3/M4/NUE/book features — ✅ diff is search-only + docs.

## Remaining risks / next steps

Make/unmake + incremental Zobrist (speed), transposition table, aspiration
windows, draw rules, positional evaluation terms, repeated benchmark runs
(median of N) before quoting NPS. Recommend M3 only after a follow-up
correctness review of this milestone.
