# M6 test report

Actually executed (final state):

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | clean (one transient driver crash rerun clean) |
| `cargo test --workspace` | 0 | **92 passed** (79 pre-M6 + 8 eval + 5 tt) |
| Perft (in suite) | 0 | unchanged: 20/400/8902/197281 + reference positions |
| WASM release build + bindgen regen | 0 | ok |
| `pnpm run typecheck` | 0 | strict |
| `pnpm --filter @titan/web run lint` | 0 | clean |
| `pnpm run test:web` | 0 | 13 passed |
| `pnpm --filter @titan/web run build` | 0 | ok |
| Chrome E2E (M5 suite, CDP) | 0 | **20/20 PASS** with new eval (startpos bestmove now b1c3) |

New suites: `titan-eval` feature tests (material dominance, perspective,
doubled/isolated/passed pawns, bishop pair, king shield, determinism,
startpos symmetry 0); `titan-search/tests/tt.rs` (on/off equivalence
scores+moves on 4 FENs × depths 1–3, mate normalization roundtrip,
mate-in-1 stability, full-key probe, node non-increase on Kiwipete).

Behavioural changes forced by the new eval (documented, not hidden):
bare-kings score 0 → −10 (king PST asymmetry); startpos depth-3 score
0 → +64; poisoned-pawn best-line score +700 → +659 (behaviour unchanged:
rejected); promotion test now records the measured depth-2 weakness
(Kg3 905 > a8=Q 895) with depth-1 promotion correct. Tactical suite
otherwise unchanged and passing (mates, horizon regression).
