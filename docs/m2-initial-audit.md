# M2 initial audit

Date: 2026-12-11 (recorded at audit time). Baseline commit: `6559a7d`
("M0+M1: workspace foundation and chess core"), branch `main`, working tree
clean at audit start. Repository was **not** modified before this audit.

## Actual repository state

- Cargo workspace (resolver 2): `titan-core`, `titan-eval`, `titan-search`,
  `titan-protocol`, `titan-wasm`. Web: pnpm workspace `apps/web` + 3 packages.
- `unsafe_code = "forbid"` workspace-wide. No external Rust dependencies.
- HEAD matches the historical M0/M1 report; nothing material diverged.

## Existing APIs relevant to search

- `titan_core::Position`: `side_to_move()`, `in_check(color)`,
  `is_square_attacked(sq, by)`, `piece_at(sq)`, `king_square(color)`,
  immutable `make_move(&Move) -> Position`, `find_move_uci`, FEN
  `from_fen`/`to_fen`, `zobrist_key()`, castling/ep/clock accessors.
- `titan_core::generate_legal(pos) -> Vec<Move>`, `generate_pseudo`, `perft`.
  `Move` carries `from/to/promo/capture/double_push/en_passant/castle` flags.
- `titan_eval::evaluate(pos) -> i32`: material-only, centipawns **from the
  side-to-move perspective** (exactly negamax's convention);
  `evaluate_white` for White-perspective. King sentinel 20000 both sides
  (cancels out when both kings present, as required for legal positions).
- `titan_search` (pre-M2): `greedy_best_move` (depth-1 material, used by
  `titan-wasm` — must keep working), `ordering::{score_move, order_moves}`
  (MVV-LVA-ish), `TimeManager { deadline }` (unused by any search yet),
  stub modules `alphabeta/quiescence/transposition` (doc-only).

## Baseline test results (actually executed)

`cargo test --workspace` → exit 0: titan-core fen 5 + movegen 10 + perft 6 = **21 passed**,
all other crates 0 tests. Toolchain: cargo/rustc 1.100.1 (windows-gnu local
override; see phase-0 report). Machine: AMD Ryzen 5 PRO 5650U, 12 logical
processors, Windows 10.0.26300.

## Identified technical risks / API limitations

1. **Immutable `make_move`** clones the position per node and Zobrist is
   recomputed from scratch: correct, but search will be slower than a
   make/unmake engine. Accept for M2 (correctness first); benchmark honestly.
2. **No draw rules** (fifty-move, repetition, insufficient material) in core:
   search treats such positions as normal play nodes. Documented limitation,
   not changed in M2 (core change risk > benefit).
3. **No transposition table yet**: M2 scope lists none; scores must be
   reproducible without TT nondeterminism. `transposition.rs` stays a
   documented stub.
4. **Material-only eval**: mate/stalemate handling must come from search
   terminal detection, not eval. King sentinel cancels only in legal
   positions (both kings present) — search only visits legal positions.
5. **Time checks**: wall-clock deadline needs periodic polling (every N
   nodes) to bound overhead; granularity documented in search design.
6. `titan-wasm` depends on `greedy_best_move`: keep that API stable.

## Proposed implementation plan

1. `titan-search`: public types (`SearchLimits`, `SearchResult`, `SearchStats`,
   `TerminationReason`), negamax alpha-beta with triangular PV table,
   quiescence (captures/promotions; full evasions in check; stand-pat only
   when not in check; ply cap), iterative deepening preserving the last
   completed iteration, ordering = PV move then existing MVV-LVA score,
   node/time/depth limits with periodic polling.
2. Reference plain negamax (no pruning) exposed for equivalence tests.
3. Tests: perspective, mate/stalemate, AB≡reference shallow suite, PV
   replay legality, ID preservation, limits, quiescence/tactics, stats
   consistency. M1 perft rerun unchanged.
4. Benchmark example (`crates/titan-search/examples/search_bench.rs`):
   fixed FEN suite, ordering on/off identical limits, raw nodes/time/NPS.
5. Docs: `m2-search-design.md`, `m2-test-report.md`, `m2-benchmark-report.md`,
   this audit, `m2-implementation-report.md`. Commit only if all gates pass.
