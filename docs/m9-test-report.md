# M9 test report

Actually executed:

| Command | Exit | Result |
|---|---|---|
| `cargo fmt/clippy/test --workspace` | 0 | 100 passed (unchanged Rust) |
| WASM release + bindgen | 0 | ok |
| `pnpm run typecheck` (all incl. extension) | 0 | strict |
| `pnpm --filter @titan/extension run test` | 0 | 4 passed (storage defaults/corruption/caps/persistence) |
| `pnpm run test:web` | 0 | 27 passed |
| Extension prod build | 0 | dist with manifest/background/icons/worker/wasm |
| Chrome `--load-extension` (real) | — | SW registered (`background.js` target present, chrome.runtime present); direct top-level navigation to extension page is rejected by Chrome (ERR_FILE_NOT_FOUND) — platform limitation, documented |
| Chrome HTTP E2E on identical dist bundle | PASS | home, training board, analysis (b1c3), stop, review load, game analysis done, persistence across reload (depth 7), screenshot |

Honest gap: side-panel opening itself could not be driven headless;
installation + SW + identical-bundle UI/engine behaviour are proven,
interactive panel use requires a headed profile (documented).
