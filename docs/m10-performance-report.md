# M10 performance report (measured)

Native (medians of harness repetitions):
- TT on/off identical scores/moves; TT on nodes −22%…−63% (see M6
  bench table; rerun in M10 reproduced identical node counts).
- Perft: startpos d4 197281 nodes in ~39 ms (~5.0M nps); Kiwipete d3
  97862 in ~12 ms.
- Search NPS ~0.22–0.71M depending on position/run (immutable make_move).

Browser/WASM (Chrome headless, extension dist via HTTP + M8 runs):
- Startup→home ~1.6 s incl. browser warmup; worker/WASM init inside.
- Analysis depth 4 startpos: ~0.2 s click→result; nodes identical to
  native (3623).
- PGN parse+replay (7 plies via worker): <1 s incl. polling.
- Cancel: ≤ one depth slice (observed 0.2–3 s at depth 12).
- Storage ops: sub-ms local writes (settings persist across reload).

Variability: NPS varies ±30% run-to-run on this shared machine; node
counts bit-identical. No memory profiling instrumentation beyond
lifecycle correctness (single worker, disposed on teardown).
