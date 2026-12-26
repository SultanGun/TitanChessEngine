# M7 implementation report — Real-time position intelligence sandbox

Baseline `3f59646`. Verdict: **PASS**.

Delivered (frontend-only; no Rust changes):
- `sandbox/PositionSource.ts` — source-agnostic observation interface +
  controlled `SimulatorSource` (monotonic revisions, authorized inputs
  only; no external/live-game adapters by design).
- `sandbox/synchronizer.ts` — race-safe sync manager: revision ordering,
  async-validation stale-drop, canonical dedup with positionId restore,
  rejection preserves previous valid state, reset.
- `sandbox/scheduler.ts` — debounced auto-analysis, cancel-obsolete,
  stale progress/result rejection (positionId + client requestIds),
  pause/resume/stop, worker-failure recovery via client factory,
  latency/stale/duplicate metrics. Cancellation bounded by one depth
  slice (documented, never claimed instant).
- `sandbox/SandboxApp.tsx` — dashboard (board, FEN, positionId, source/
  engine/scheduler status, best move, white-relative eval bar + raw
  side-to-move score, depth/nodes/nps/PV, metrics line, honest
  material+PST labelling) behind `#sandbox` mode; M5 manual screen
  unchanged and regression-green.

Verification: fmt/clippy 0 · cargo 92 · wasm/bindgen 0 · tsc/lint/
vitest 20 · prod build 0 · Chrome E2E sandbox PASS + M5 E2E 20/20.

Limitations: simulator-only sources; cancel latency slice-bounded;
dashboard depth fixed at 4 (config plumbing exists in scheduler deps);
E2E is a bounded CDP script. Recommend M8 only after review.
