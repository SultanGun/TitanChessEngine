# Top-level tests

- `perft/` — reference perft positions (mirrored by `crates/titan-core/tests/perft.rs`)
- `positions/` — curated FEN positions for manual/engine testing
- `tactical/` — tactical test suites (M2+, once search exists)
- `regression/` — regression FENs for fixed bugs (add one per bug, with the
  expected legal-move/perft result in the test that uses it)
- `browser/` — browser-level tests (M2+, once the worker/WASM wiring exists)

The executable M1 suites live in `crates/titan-core/tests/` and run via
`cargo test --workspace`.
