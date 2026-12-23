# M3 implementation report — UCI protocol & engine runtime

Baseline `6515360`. Verdict: **PASS**.

## Implemented

- **`titan-search`**: backward-compatible `search_with_hook(pos, limits,
  Option<Arc<AtomicBool>>, Option<cb>)` + `IterationInfo` + new
  `TerminationReason::Stopped`. `search()` delegates with `None`s;
  all 48 pre-M3 tests pass unchanged.
- **`titan-protocol::uci`**: structured parser (`uci/isready/quit/stop/
  ucinewgame/debug on|off/position startpos|fen [moves]/go depth|nodes|
  movetime|infinite`), typed `UciError`/`EngineError`, UCI score/mate
  formatting, `info`/`bestmove` formatters, legal move replay with
  error-preserves-position semantics. Legacy protocol untouched.
- **`crates/titan-engine`** (new workspace member): `Engine` state,
  one worker thread per `go`, `mpsc` events (completed-iteration infos,
  exactly one Done), cooperative stop via `Arc<AtomicBool>`
  (2048-node poll), second-go supersedes, position lifecycle.
- **`apps/engine-cli`** (new binary `titan`): stdin feeder thread +
  channel, stdout protocol-only output (flushed per line), diagnostics
  to stderr `info string …`, quit/EOF drain contract (one bestmove per
  accepted go, no lost/duplicated bestmoves), graceful shutdown.

## Files

Created: `crates/titan-protocol/src/uci.rs`,
`crates/titan-protocol/tests/uci.rs`, `crates/titan-engine/{Cargo.toml,
src/lib.rs,tests/engine.rs}`, `apps/engine-cli/{Cargo.toml,src/main.rs,
tests/uci_integration.rs}`, `docs/m3-{initial-audit,uci-design,
test-report,implementation-report}.md`.
Modified: workspace `Cargo.toml` (2 members), `titan-search`
(alphabeta/search/lib — hook only), `titan-protocol/{Cargo.toml,lib.rs}`.
No core/eval/wasm/web changes; no existing test weakened.

## Verification (executed)

`cargo fmt --all -- --check` 0 · `cargo clippy --workspace --all-targets
-- -D warnings` 0 · `cargo test --workspace` **72 passed / 0 failed** ·
wasm build 0 · release CLI build 0 · runtime transcripts recorded in
`m3-uci-design.md` (handshake, startpos search, mate-in-1; stop-during-
infinite covered by integration test).

## Remaining limitations / risks

No clock commands or `setoption` (rejected safely); `nps 0` on <1 ms
iterations; stop latency ≤2048 nodes; search strength unchanged
(material eval). pnpm workspace glob `apps/*` now also matches the Rust
crate dir — harmless today (no package.json there), revisit if pnpm
strictness changes. Recommended M4 (browser/WASM wiring) only after
review of this milestone.
