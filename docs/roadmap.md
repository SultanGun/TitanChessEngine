# Roadmap

## M0 — Repository foundation ✅

Cargo + pnpm workspaces, five Rust crates, web scaffold, strict TS,
ESLint/Vitest, rustfmt/Clippy gates, CI, WASM target. See
`docs/phase-0-report.md`.

## M1 — Chess core ✅

Bitboards, FEN (parse/serialize/validate), attacks, legal movegen,
Zobrist, perft D1–D4 + reference positions. See `docs/phase-1-report.md`.

## M2 — Search + playable analysis (next)

- Alpha-beta (negamax), quiescence, iterative deepening, transposition
  table (Zobrist), time management, killer/history ordering.
- Positional evaluation terms (see `docs/evaluation-design.md`).
- `wasm-bindgen` bindings for `titan-wasm`, Web Worker transport behind
  `packages/engine-client`, move application in the worker (not the UI thread).
- Incremental make/unmake if profiling demands it (current design is
  immutable `make_move`).

## M3 — Analysis UI

Interactive board, legal-move highlighting, engine lines/eval graph,
FEN/PGN import-export, game review. Component scaffolding exists under
`apps/web/src/components/{board,analysis,evaluation,layout}`.

## M4+ — Strength & polish

Tuning (self-play/SPRT), opening book policy, endgame tablebase
considerations, benchmarking programme (`docs/benchmarking.md`),
accessibility and mobile layout for the web app.

Explicit non-goal until M2 is proven: any UCI/GUI compatibility claims
beyond the internal protocol in `titan-protocol`.
