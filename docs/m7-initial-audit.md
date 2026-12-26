# M7 initial audit

Baseline `3f59646` verified (branch `main`, clean tree). Baseline
re-executed: `cargo test --workspace` → 92 passed; web vitest → 13 passed.

## Product boundary (binding for this milestone)

Controlled simulator only. No Chess.com/active-game integration, no live
move recommendations for real games, source-agnostic adapter restricted
to authorized inputs. The sandbox analyses positions played in TITAN's
own simulator — a local analysis tool, nothing more.

## Existing architecture (reusable)

- M5 `App.tsx`: manual board + history + analysis, all state in one
  component. M7 MUST NOT destabilize it: sandbox is a separate mode
  (`SandboxApp`) sharing Board/WorkerEngineClient, manual screen kept.
- `WorkerEngineClient`: init (idempotent), validateFen, applyMoves,
  analyze (monotonic requestIds, stale-drop), cancel (bounded ≤1 depth
  slice), dispose. Recovery = dispose + fresh client (scheduler factory).
- Worker protocol already emits per-depth PROGRESS (completed
  iterations) → scheduler can forward progress without protocol changes.
- WASM validate/analyze are authoritative; TS never checks legality.

## Gaps M7 must fill

No observation abstraction, no dedupe/revision sync, no auto-analysis
scheduler, no latency/stale metrics. All are frontend-only modules
(`src/lib/`), no Rust changes required.
