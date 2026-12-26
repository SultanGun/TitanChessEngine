# M8 performance report (measured)

Machine: Ryzen 5 PRO 5650U, Chrome 159 headless, release WASM.

- PGN parse+replay (7-ply sample through worker): ~450–880 ms wall in
  CDP probes (includes worker init on first load; native Rust parse is
  microseconds — poll granularity dominates the measurement).
- Full-game analysis (8 positions, depth 3): ~0.65–1.3 s end-to-end in
  browser E2E; per-position ~80–160 ms at depth 3 (native TT bench
  context: comparable positions ~10⁴–10⁵ nodes).
- Cancellation: pipeline observed reaching cancelled/done within the
  E2E probe window; bounded by one depth slice by design.
- UI responsiveness: main-thread probes responsive during analysis
  (search in worker); no unbounded queues (sequential runner, cache
  bounded by game length).
