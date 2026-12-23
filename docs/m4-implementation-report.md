# M4 implementation report — Browser & WebAssembly integration

Baseline `e5cc905`. Verdict: **PASS**.

Delivered: wasm-bindgen API in `titan-wasm` (init/validate/analyze/
analyze_step, structured JSON errors, material-only side-to-move scores
with mate conversion); typed Web Worker with per-depth cooperative
chunking + requestId stale-drop; `WorkerEngineClient` (init, validate,
analyze, cancel, dispose, status machine idle/loading/ready/analyzing/
stopping/error); React analysis screen (status, FEN input+validation,
depth/node controls, start/stop, bestmove/eval/depth/nodes/nps/PV with
honest material-eval labelling). Native search APIs preserved;
`titan-search` gained only a cfg-gated `web-time` clock alias for wasm32.

Files created: `crates/titan-wasm/tests/wasm_api.rs`,
`apps/web/src/workers/{protocol.ts,engine-worker.ts}`,
`packages/engine-client/src/{index.ts(rewrite),protocol.ts}`,
`apps/web/tests/engine-client.test.ts`, docs `m4-{initial-audit,
browser-architecture,wasm-api,test-report,benchmark-report,
implementation-report}.md`. Modified: `titan-wasm/{Cargo.toml,src/lib.rs}`,
`titan-search/{Cargo.toml,alphabeta.rs,search.rs,time_manager.rs}`,
`apps/web/{vite.config.ts,tsconfig.json,eslint.config.js,src/app/App.tsx,
package.json}` (+`@types/node` devDep), root `Cargo.lock`, `.gitignore`
(generated wasm ignored; CI must run the bindgen step — see m4-wasm-api.md).

Verification: fmt 0 · clippy `-D warnings` 0 · cargo test 75 passed ·
wasm builds 0 · tsc/lint/vitest/build 0 · real Chrome E2E pass
(ready→search→invalid FEN→cancel→ready, results match native node
counts). Details in m4-test-report.md / m4-benchmark-report.md.

Limitations: cancel latency bounded by one depth slice (inherent to
sync WASM); no board UI (text analysis only — M5 territory); ESLint
excludes type-syntax files (strict tsc gates them); browser E2E is a
scripted CDP check, not a Playwright suite. Recommend M5 only after
review.
