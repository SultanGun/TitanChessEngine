# M4 test report

Actually executed (final state):

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 0 warnings |
| `cargo test --workspace` | 0 | 75 passed (72 pre-M4 + 3 titan-wasm) |
| `cargo build -p titan-wasm --target wasm32-unknown-unknown` (+ release) | 0 | builds; wasm-bindgen 0.2.130 output generated |
| `pnpm run typecheck` | 0 | all packages + web |
| `pnpm --filter @titan/web run lint` | 0 | clean (TS-parser-excluded files gated by strict tsc) |
| `pnpm run test:web` | 0 | 5 passed (smoke 2 + client/protocol 3) |
| `pnpm --filter @titan/web run build` | 0 | dist with bundled worker + wasm assets |
| Chrome 159 headless E2E (CDP script) | 0 | ready → analyze (a2a3, depth 4, 3623 nodes, PV legal) → invalid-FEN error shown → cancel → ready; main-thread probe 1–5 ms |

## Bugs found by real-browser testing (not by mocks)

1. `std::Instant` panics on wasm32 (`RuntimeError: unreachable` on first
   search). Fixed: `web-time` cfg alias in titan-search (native path
   unchanged, target-gated dependency).
2. Vite did not bundle the worker when referenced from the client
   package; fixed with app-side worker factory + `worker.format=es`,
   plus a Vite plugin copying bindgen assets (build fails loudly if
   missing).
3. Client status clobber: stale null-requestId ERROR flipped
   ready→error after a cancelled search completed. Fixed: only
   active/init errors change status.
4. Bindings take `u64` → JS `bigint`; worker now passes `BigInt(...)`.

## Known test gaps

Browser E2E is a bounded CDP script (not a maintained Playwright suite);
worker logic beyond the E2E path is covered by vitest client tests with
a fake worker. Favicon 404 in local static serving is cosmetic.
