# M6 initial audit

Baseline `52456cf` verified (branch `main`, clean tree). Baseline
re-executed: `cargo test --workspace` → **79 passed, 0 failed** (perft
unchanged: startpos 20/400/8902/197281). Machine: Ryzen 5 PRO 5650U,
rustc 1.100.1 gnu.

## Current state

- Eval: material only (`material_score_white`, king sentinel cancels).
  Search scores already side-to-move via `evaluate()`.
- Search: negamax AB + qsearch + iterative deepening + PV + ordering +
  limits/cancellation; `transposition.rs` is a documented placeholder
  (no TT). Stats: nodes/qnodes/qnodes_in_check/beta_cutoffs/elapsed.
- Zobrist: full key on every `Position` (`zobrist_key()`), recomputed
  per move — directly usable for TT (no incremental update needed for
  correctness; collisions checked by full 64-bit key compare).
- WASM/UCI/browser all consume `search()`/`SearchLimits` unchanged;
  TT must therefore be **opt-in via SearchLimits** with deterministic
  default behaviour preserved for existing tests (equivalence tests
  compare AB vs reference — TT on must keep identical scores).

## Risks

- Eval changes change search scores everywhere (tactics tests use
  material expectations like +700 queen-vs-2-pawns — will need updating
  to *behavioural* assertions, explicitly documented, not silent edits).
- TT mate-score normalization bugs are the classic correctness trap;
  covered by dedicated tests.
- Immutable make_move caps NPS (~0.25–0.5M); TT gains may look small at
  shallow depths — benchmark at depths where transpositions occur.

## Plan

1. Eval: PST (mg/eg tapered), pawn structure (doubled/isolated/passed),
   mobility (cheap attack-count via core attack tables), bishop pair,
   king-safety pawn shield; phase from non-pawn material. Unit tests
   per feature.
2. TT: fixed-size table (configurable entries via limits, default
   1<<20), key+depth+bound+score+bestmove, mate normalization,
   depth-preferred replacement, hash-move ordering; stats probes/hits/
   cutoffs/occupancy + eval-call counter.
3. A/B benchmarks TT on/off + eval-only-vs-material at fixed depths,
   3 repetitions, medians.
