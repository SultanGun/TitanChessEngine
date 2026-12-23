# M3 initial audit

Date: recorded at audit time. Baseline `6515360` verified (branch `main`,
clean tree). No user changes pending. Toolchain: cargo/rustc 1.100.1
(windows-gnu local override), WASM target builds. Baseline re-executed:
`cargo test --workspace` → **48 passed, 0 failed**; wasm build → exit 0.

## Current state

- Workspace: `titan-core` (bitboards/FEN/movegen/perft, immutable
  `make_move`), `titan-eval` (material), `titan-search` (negamax AB +
  qsearch + iterative deepening + PV + ordering + limits; deterministic,
  no threads, no callbacks), `titan-protocol` (legacy internal text
  protocol: `perft/fen/moves/eval/quit` — namespace collision with UCI
  `quit` noted), `titan-wasm` (plain cdylib, uses `greedy_best_move`).
- `apps/` currently contains only `web` (pnpm). No Rust binary exists.
- Search limits today: depth/nodes/time — deadline polled every 2048
  nodes inside search (`on_node`). **No external cancellation hook and
  no per-iteration callback exist** — both needed for honest UCI
  `info` lines and responsive `stop`.

## APIs UCI needs (all present)

- `Position::from_fen` (strict, typed `FenError`), `to_fen`,
  `find_move_uci` (legal-move lookup — perfect for `position ... moves`),
  `Move::to_uci`/`parse_uci`, `generate_legal`.
- `search(pos, &SearchLimits) -> SearchResult` (score side-to-move,
  completed_depth, PV, stats nodes/qnodes/elapsed, mate encoding via
  `SCORE_MATE`). `SearchLimits{max_depth, max_nodes, max_time_ms,
  use_quiescence, ordering}` maps 1:1 from `go depth/nodes/movetime`.

## Gaps to close in M3

1. Cancellation: add an optional `&AtomicBool` stop flag + optional
   per-iteration callback to `titan-search` (backward-compatible:
   `search()` delegates to `search_with_hook()` with `None`).
2. New workspace member `crates/titan-engine` (engine state, worker
   thread, channels) and binary `apps/engine-cli` — note: `apps/web`
   is a pnpm package; a Rust binary crate under `apps/engine-cli`
   coexists fine (different toolchains), decision documented in
   `docs/m3-uci-design.md`.
3. `titan-protocol`: add UCI module alongside legacy protocol (legacy
   API untouched, its tests/behaviour preserved).
4. No changes needed in core/eval/wasm.
