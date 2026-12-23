# M4 browser architecture

```
React (App.tsx) ── WorkerEngineClient (packages/engine-client)
                        │ postMessage, monotonic requestId
                   Web Worker (apps/web/src/workers/engine-worker.ts)
                        │ wasm-bindgen calls
                   titan-wasm ── titan-search ── titan-core/eval
```

- UI never imports wasm-bindgen directly; only the worker does.
- Worker executes one `analyze_step` per depth and yields via
  `setTimeout(0)` between depths — this is the cooperative cancellation
  point (see m4-wasm-api.md). Cancel latency ≤ one depth slice.
- Stale protection twice: worker drops superseded requestIds; client
  drops results whose requestId ≠ active.
- `titan-engine`/UCI CLI untouched and independent; no Rust thread code
  runs in the browser (single-threaded WASM, no shared memory, no COOP/
  COEP requirement — headers are sent by the test server only as a bonus).
- Scores: material-only cp from side-to-move perspective; mate shown as
  `mate N`; UI labels this explicitly. No eval bar (perspective would
  mislead without white-relative conversion; text only).
