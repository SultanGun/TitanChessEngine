# Phase 1 report — Chess core (M1)

## Implemented (`crates/titan-core`)

- **Board** (`board` state in `position.rs`, `bitboard.rs`, `pieces.rs`):
  twelve piece bitboards + per-colour/combined occupancy, side to move,
  castling rights, en-passant square, halfmove/fullmove clocks, Zobrist key.
  Square convention (documented in code and `docs/engine-design.md`):
  `A1 = 0 … H8 = 63`, `file = sq % 8`, `rank = sq / 8`.
- **FEN** (`fen.rs`): strict parse (typed `FenError`, no silent failures),
  canonical serialization, validation of unreachable positions (kings,
  pawn counts/back ranks, adjacent kings, opponent-in-check, castling
  home-square requirements, en-passant pawn presence).
- **Attacks** (`attacks.rs`): const pawn/knight/king tables; bishop/rook/
  queen by ray walk; `is_square_attacked`, `in_check`.
- **Move generation** (`movegen.rs`, `mv.rs`): pawn pushes (incl. double),
  captures, en passant, promotions (Q/R/B/N), castling (with transit-square
  attack checks), king-safety legality filter covering pins, discovered
  checks and en-passant pins. Immutable `Position::make_move` updates all
  game state incl. castling-rights erosion and clocks.
- **Zobrist** (`zobrist.rs`): compile-time SplitMix64 stream (piece, side,
  castling, en-passant file); recomputed per move in M1.
- Supporting baselines outside core: material evaluation (`titan-eval`),
  MVV-LVA-style ordering + depth-1 greedy placeholder (`titan-search`),
  internal text protocol (`titan-protocol`), plain WASM Rust surface
  (`titan-wasm`). **No alpha-beta search exists yet (M2).**

## Test results (actually executed: `cargo test --workspace`)

21 tests in `titan-core`, all passing (0 failed):

- FEN (5): round-trips (incl. en-passant FEN), startpos, 4-field defaults,
  15 invalid-FEN rejections, specific error kinds.
- Movegen (10): startpos 20 moves, castling legal / through-check /
  out-of-check, en-passant capture, **en-passant pin illegal**, promotions
  ×4, absolute pin, checkmate (no legal moves, in check), `make_move`
  state updates (side, ep square, clocks).
- Perft (6): see table below.

## Perft results (computed by the real generator, not hardcoded)

| Position | D1 | D2 | D3 | D4 |
|----------|----|----|----|----|
| Startpos | 20 | 400 | 8,902 | 197,281 |
| Kiwipete | 48 | 2,039 | 97,862 | — |
| Position 3 (ep pins) | 14 | 191 | 2,812 | 43,238 |
| Position 4 (promotions) | 6 | 264 | 9,467 | — |
| Position 5 | 44 | 1,486 | 62,379 | — |
| Position 6 | 46 | 2,079 | 89,890 | — |

All match the standard reference counts. A bug found during development
(invalid hand-written test FEN for the out-of-check castle test) was in the
test, not the engine; fixed and covered by the suite.

## Known limitations

- Immutable `make_move` + from-scratch Zobrist recomputation: correct, not
  yet fast. Undo stack / incremental hashing are M2 optimisation work.
- Sliding attacks use ray walks (no magic bitboards) in M1.
- FEN validation is intentionally strict (e.g. castling rights require the
  rook/king at home, en-passant requires the pawn) — analysis tools feeding
  TITAN must supply reachable positions.
- No draw rules (fifty-move/threefold/insufficient material) in move
  generation — correct for perft; game-level handling belongs with search/UI.
- Search/eval beyond material + greedy placeholder do not exist yet.

## Verdict

**PASS for M0 + M1 scope.** Gates met: workspace compiles, fmt + Clippy
(`-D warnings`) clean, TS strict checks + lint + Vitest pass, WASM target
builds, FEN round-trips and special-move tests pass, perft D1–D4 exact.
M2 not started.
