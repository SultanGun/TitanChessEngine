# M7 existing architecture (pre-M7 snapshot)

Layers: React App (board+history+analysis state) → WorkerEngineClient →
engine-worker (per-depth chunked analyze_step, CANCEL between depths) →
titan-wasm → titan-search (negamax+TT, material+PST eval) → titan-core.

Cancellation: cooperative flag in native; in browser, cancel is checked
between depth slices on the worker (latency ≤ one slice, M4-documented).
Stale protection: monotonic requestId both sides.

State today: single-component useState cluster in App.tsx; pure helpers
in lib/history.ts + lib/eval.ts (unit-tested). Tests: vitest 13 (history,
eval conversion, client fake-worker, protocol), Chrome CDP E2E 20
scenarios covering the M5 board. Benchmark harness: search_bench +
tt_bench examples (native).
