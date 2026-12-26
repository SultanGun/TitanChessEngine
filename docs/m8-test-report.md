# M8 test report

Actually executed (final state):

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | clean |
| `cargo test --workspace` | 0 | **100 passed** (92 pre-M8 + 8 PGN) |
| WASM release + bindgen | 0 | ok |
| `pnpm run typecheck` | 0 | strict |
| `pnpm --filter @titan/web run lint` | 0 | clean |
| `pnpm run test:web` | 0 | **27 passed** (classify 7 new) |
| `pnpm --filter @titan/web run build` | 0 | ok |
| Chrome E2E review suite | PASS | import+metadata, movelist, navigation+FEN sync, full analysis (8/8), classifications, graph click nav, export buttons, malformed/illegal PGN error+preservation, cancel, mobile no-overflow, screenshot |
| Chrome E2E M5 suite (regression) | PASS | 20/20 |

Parser/replay Rust tests: standard game, multi-game, comments+NAGs,
nested variations preserved, castling/en-passant/promotion replay,
malformed (tag/comment/variation/result), illegal SAN stops replay,
missing optional headers. Classification tests: white/black perspective,
blunder sign flip, forced, unanalysed, mate transitions, thresholds.
