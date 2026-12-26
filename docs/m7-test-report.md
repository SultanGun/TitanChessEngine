# M7 test report

Actually executed (final state):

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | clean |
| `cargo test --workspace` | 0 | 92 passed (perft unchanged) |
| WASM release build + bindgen | 0 | ok |
| `pnpm run typecheck` | 0 | strict |
| `pnpm --filter @titan/web run lint` | 0 | clean |
| `pnpm run test:web` | 0 | **20 passed** (13 prior + 7 sandbox: source revisions, sync validate/dedupe/reject, stale-validation drop, reset, scheduler debounce-newest-only, worker-failure recovery, pause/resume) |
| `pnpm --filter @titan/web run build` | 0 | ok |
| Chrome E2E (sandbox suite) | 0 | **PASS** (init, start-observation sync, auto-analysis, legal move, rapid cancel/invalidate, reset, rapid settle, invalid preserved, restart cycles, pause/resume, mobile no-overflow, refresh recovery) |
| Chrome E2E (M5 suite) | 0 | 20/20 PASS (regression) |

Bugs found & fixed during M7: synchronizer canonical dedup performed on
raw FEN (missed whitespace/field variants) → moved post-validation with
positionId restore; a syntax-breaking orphaned dedup block from that
edit (caught by tsc); scheduler depth fixed at 4 for sandbox latency
predictability. One E2E scenario (rapid settle) initially raced the
test's own polling; root-caused via isolated probe (pipeline correct),
then passed deterministically in the full run.
