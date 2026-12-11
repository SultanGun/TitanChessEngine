# TITAN Chess Engine

An independent, browser-first chess engine written from scratch in Rust +
WebAssembly with a React/TypeScript frontend. TITAN is **not** a fork, copy,
or wrapper of Stockfish or any other engine.

## Status: M0 + M1 complete

- **M0 — Repository foundation:** Cargo workspace (5 crates), pnpm workspace
  (`apps/web`, 3 packages), strict TypeScript, ESLint, Vitest, rustfmt,
  Clippy, GitHub Actions CI, WASM build target.
- **M1 — Chess core:** 64-bit bitboards, FEN parse/serialize/validate,
  attack detection, fully legal move generation (castling, en passant,
  promotions, pins/checks), Zobrist hashing, perft-validated.

Search (alpha-beta), positional evaluation, UCI and the interactive board
are later milestones — see `docs/roadmap.md`. Nothing in M0/M1 claims
playing strength; `titan-search` exposes only a depth-1 material-greedy
placeholder for plumbing tests.

## Layout

```
crates/   titan-core · titan-search · titan-eval · titan-protocol · titan-wasm
apps/web  Vite + React + TS app (scaffold in M0/M1)
packages/ chess-types · engine-client · ui-components
tests/    perft · positions · tactical · regression · browser
docs/     architecture, engine design, evaluation, benchmarking, roadmap, phase reports
```

## Quick checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p titan-wasm --target wasm32-unknown-unknown

pnpm install
pnpm run typecheck
pnpm --filter @titan/web run lint
pnpm run test:web
```

Perft (startpos) is validated by the test suite: depth 1 = 20, 2 = 400,
3 = 8902, 4 = 197281, computed through the real move generator.

## Conventions

- Squares: `A1 = 0 … H8 = 63` (`file = sq % 8`, `rank = sq / 8`).
- No `unsafe` Rust (workspace lint: `unsafe_code = "forbid"`).
- No hidden global mutable state; attack/Zobrist tables are `const`.

See `docs/architecture.md` and `docs/engine-design.md`.
