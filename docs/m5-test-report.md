# M5 test report

Actually executed (final state):

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 0 warnings |
| `cargo test --workspace` | 0 | **79 passed** (75 pre-M5 + 4 SAN tests in titan-core) |
| WASM release build + wasm-bindgen regen | 0 | ok |
| `pnpm run typecheck` | 0 | strict, all packages |
| `pnpm --filter @titan/web run lint` | 0 | clean; TS-syntax files excluded (espree limit, documented in config) — strict tsc is their gate |
| `pnpm run test:web` | 0 | **13 passed** (smoke 2 + client/protocol 3 + history/eval 8) |
| `pnpm --filter @titan/web run build` | 0 | dist ok |
| Chrome 159 headless E2E (bounded CDP script, 20 scenarios) | 0 | **20/20 PASS** |

E2E evidence (real built app, real WASM): init+board+startpos pieces,
legal move e2e4 (highlight + applied), illegal rejected, undo, redo,
branching (e4/d4 line), FEN import, invalid FEN preserved position,
promotion dialog→queen (no auto-promote), analysis completes (bestmove
a2a3 + PV), PV preview leaves history unchanged, stop during depth-12
(~0.2–1.1 s), stale analysis cleared on move, board flip (h1 first),
mobile 390px no horizontal overflow (430/430), garbage FEN handled
visibly. Screenshot `m5-ready.png`: board with pieces, last-move
highlight, SAN move list ("1. e4"), dark panels.

Bugs found by tests: SAN expectations in my own tests (a8=Q+ is check;
Ra8+ not mate in the stripped FEN; Kd1 illegal) — engine was correct in
each case; FEN validation hang hypothesis disproved (path was Load FEN,
not Analyze). Client gained a 5 s validate timeout + worker try/catch
around WASM calls as defensive hardening.
