# Architecture

## Layers (dependency direction is one-way, top depends on bottom)

```
apps/web (React/TS) ──> packages/engine-client ──> (M2) Web Worker ──> titan-wasm
packages/ui-components     packages/chess-types        (types only)
crates/titan-wasm ──> titan-search ──> titan-eval ──> titan-core
crates/titan-protocol ───────────────^ (commands/responses over titan-core)
```

- `titan-core` — board, FEN, attacks, movegen, Zobrist. Depends on nothing.
- `titan-eval` — evaluation over `titan-core` (M1: material only).
- `titan-search` — search over `titan-core` + `titan-eval` (M1: ordering +
  depth-1 greedy placeholder; alpha-beta in M2).
- `titan-protocol` — internal text protocol (`perft`, `fen`, `moves`,
  `eval`, `quit`); a UCI layer is a later milestone.
- `titan-wasm` — `cdylib` surface over core/eval/search that compiles to
  `wasm32-unknown-unknown`. JS bindings (`wasm-bindgen`) and worker glue
  are M2; the Rust functions it will wrap already exist and are tested
  natively.

## Frontend

- `apps/web` — Vite + React + strict TypeScript scaffold (M0/M1 minimum).
- `packages/chess-types` — shared TS chess types mirroring Rust conventions.
- `packages/engine-client` — the `EngineClient` interface; the M1
  implementation fails loudly (`NotWiredEngineClient`) until M2 wiring.
- `packages/ui-components` — shared component contracts/theme tokens.

## Build / CI

GitHub Actions (`.github/workflows/ci.yml`) runs: `cargo fmt --check`,
Clippy with `-D warnings`, `cargo test --workspace`, a
`wasm32-unknown-unknown` build, plus pnpm install, strict `tsc`, ESLint and
Vitest for the web workspace.

## Decisions

- **Immutable `make_move`** in M1 (`Position::make_move(&self) -> Position`):
  correctness first; an undo stack is an M2 optimisation.
  Castling transit-square rules are enforced at generation time.
- **No magic bitboards in M1:** sliding attacks use a direct ray walk.
  Correct for all occupancies; magic/PDEP is a later optimisation.
- **No external Rust dependencies in M1** (hand-rolled errors, SplitMix64
  Zobrist stream): fewer supply-chain variables while the rules are proven.
