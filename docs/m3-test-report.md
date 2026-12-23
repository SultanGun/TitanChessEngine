# M3 test report

All commands actually executed (final state, exit 0 unless noted).

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 0 warnings |
| `cargo test --workspace` | 0 | **72 passed** (48 pre-M3 + 8 protocol UCI + 7 engine + 9 CLI integration), 0 failed |
| `cargo build -p titan-wasm --target wasm32-unknown-unknown` | 0 | builds |
| `cargo build --release -p titan-engine-cli` | 0 | `target/release/titan.exe` |

## Suites

- `crates/titan-protocol/tests/uci.rs` (8): handshake/control parse,
  position parse (startpos/fen/moves, 4-field FEN, error kinds), go parse
  (depth/nodes/movetime/infinite + malformed), UCI move round-trip &
  rejection, legal replay + error-preserves-position, invalid FEN,
  score formatting (cp ↔ mate conversion), `bestmove (none)` when mated.
- `crates/titan-engine/tests/engine.rs` (7): handshake lines, depth
  search (infos strictly increasing depths, exactly one Done, PV head ==
  bestmove, legality), stop during infinite, second-go supersedes,
  invalid position preserves previous, mated/stalemated roots, node cap.
- `apps/engine-cli/tests/uci_integration.rs` (9, real subprocess,
  bounded timeouts): handshake/ready, startpos depth search, FEN +
  history search, nodes + movetime limits, stop during infinite,
  malformed/invalid input survival, checkmate/stalemate `(none)`,
  repeated ucinewgame+position, EOF clean exit. Asserts: stdout
  protocol-only lines, exactly one bestmove per search, clean exit codes.

## M3 bugs found & fixed during development

1. **Lost bestmove on piped `quit`/EOF**: CLI exited before the worker
   finished, printing no bestmove for an accepted `go`. Fixed: quit/EOF
   now drain the search (stop + print its one bestmove) before exiting.
2. **Duplicate final info line**: removed (depth-0 info only when zero
   iterations completed).
3. **`Box::leak` stop-flag design** replaced with `Arc<AtomicBool>`
   (no per-search leak).
