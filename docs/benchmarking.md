# Benchmarking

No benchmark harness is wired in M0/M1 (there is no search to measure yet).
Planned, in order:

1. **Perft throughput**: nodes/sec at fixed depth from the reference
   positions in `crates/titan-core/tests/perft.rs` — the earliest honest
   movegen-speed signal, measured with Criterion or a small custom harness
   under `benchmarks/` on a documented machine.
2. **Search throughput**: nodes/sec and fixed-depth timing once alpha-beta
   exists (M2).
3. **Strength regression**: fixed tactical suites + self-play matches for
   every evaluation/search change (SPRT or fixed-game-count gates).

Rules for any reported number: state the machine, compiler flags
(release profile: opt-level 3, thin LTO, codegen-units 1), depth/positions,
and whether the run actually happened. Never report a benchmark that was
not executed.
