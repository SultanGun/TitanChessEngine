# M4 initial audit

Date: recorded at audit time. Baseline `e5cc905` verified (branch `main`,
clean tree). Baseline re-executed: `cargo test --workspace` → **72 passed,
0 failed**; wasm32 target installed; Chrome 159.0.8154.112 available;
Node v26.13.0, pnpm 9.15.0. `wasm-pack` absent; `wasm-bindgen` CLI
0.2.130 installed to `D:\titan-dev\wasm-tools` from the official release
tarball (`cargo install` fails on this box: no MSVC linker for host tools).

## Findings

- `titan-wasm` today: plain cdylib surface (`perft_for_fen`,
  `legal_moves_uci`, `evaluate_fen`, `greedy_move_fen`) — compiles to
  wasm32 but is **not browser-ready**: no JS bindings, no init, greedy
  placeholder is not search. Must be replaced/wrapped properly in M4
  while keeping native tests green.
- `titan-search` cancellation already exists in a browser-compatible
  form: synchronous search polling an `Arc<AtomicBool>` every 2048 nodes
  via `search_with_hook` (+ per-iteration callback). In single-threaded
  WASM, `Arc<AtomicBool>` works (atomics feature not required for
  non-shared use — plain atomic load/store on one thread is fine), but
  a synchronous search call blocks the worker's event loop: a `CANCEL`
  message cannot be processed mid-search. **Design consequence (M4):**
  analysis runs in bounded chunks on the worker: the worker runs search
  slices (depth-limited iterations via repeated `go depth k` calls
  through callback-driven chunking is not possible mid-search), so M4
  uses a cooperative scheme — each `ANALYZE` runs the full bounded
  search but the UI-visible cancellation latency is bounded by the
  search's own limits; cancellation is additionally guaranteed by
  (a) node/depth caps chosen by the user and (b) worker-side request IDs
  so a late result for a superseded search is discarded. True mid-search
  preemption inside one synchronous WASM call is impossible without
  shared-memory threads; M4 documents this honestly and bounds it via
  chunked depth stepping at the worker level: the worker executes
  iterative deepening itself, one depth per event-loop turn (each turn
  is a separate bounded `search` call at fixed depth with the shared
  node budget), checking for CANCEL messages between depths. Depth
  granularity bounds cancellation latency to one depth's search time.
- `titan-core` FEN API (`parse_fen` strict + `FenError`, `to_fen`,
  `Move::to_uci`) is exactly what FEN validation needs.
- `titan-engine` (worker thread per search) is native-only and stays
  out of the browser path; the UCI CLI is untouched.
- Web app: Vite + React 19 + strict TS scaffold (`App.tsx` placeholder),
  `packages/engine-client` interface + `NotWiredEngineClient`
  placeholder, `apps/web/src/workers/engine-worker.ts` stub, tests:
  1 smoke test. No board UI exists; M4 builds the minimal analysis
  screen only.
- Windows constraints: MSVC linker absent (host tools via prebuilt
  binaries), GNU rustc for native builds, pnpm needs hoisted-linker
  override locally; Chrome headless available for real browser tests.

## Plan

1. `titan-wasm`: wasm-bindgen API (`init`, `validate_fen`, `analyze`
   returning serialized result JSON string, structured errors via
   `JsError`/Result strings), keep native fns; gated `#[cfg(target_arch)]`
   usage so native tests stay green.
2. Worker: typed messages, depth-stepped chunked execution with CANCEL
   checks between depths, request IDs, progress/result/error events.
3. `engine-client`: real `WorkerEngineClient` (init/analyze/cancel/
   subscribe/dispose) replacing the placeholder for app use (placeholder
   class kept for compatibility tests).
4. React analysis screen: status (loading/ready/analyzing/stopping/
   error), FEN input + validation errors, depth/node controls,
   start/stop, result display with honest material-eval labelling and
   side-to-move perspective documented.
5. Tests: vitest (client logic with fake worker, component render via
   react-dom/server-free unit tests where feasible), plus a real Chrome
   headless integration script driving the built app over CDP-less
   `--headless --dump-dom`/virtual-time flows (or a tiny Node CDP
   client) — bounded, actual browser.
6. Benchmark native vs WASM identical positions/limits (node counts &
   scores must match; times reported separately).
