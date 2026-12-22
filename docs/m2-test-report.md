# M2 test report

All commands below were actually executed on this machine (see
`m2-implementation-report.md` for the verification log with exit codes).

## Suites

- `crates/titan-search/tests/search.rs` — 13 tests:
  alpha-beta ≡ independent plain-negamax reference (5 FENs × depths 1–3 ×
  ordering on/off, exact score equality), equal position = 0, side-to-move
  perspective (both colours win a hanging queen), checkmate root (−MATE,
  no move), stalemate root (0, no move), mate-in-1 (best move, score,
  PV = single legal move), iterative deepening preserves the completed
  depth-1 result under a node budget that dies in iteration 2, node-limit
  safe stop, zero-node fallback (legal move, empty PV), 1 ms time limit,
  depth-limit reporting, stats consistency (total = nodes+qnodes,
  cutoffs ≤ total, ratio ∈ [0,1]), in-check root must move the king.
  Every completed result also replays its PV move-by-move against
  `generate_legal` (legality) and checks PV head == best move.
- `crates/titan-search/tests/tactics.rs` — 6 tests with independently
  verified answers (table in the file header): back-rank mate, scholar's
  mate Qxf7#, smothered mate Nf7#, win hanging queen, promote to queen,
  poisoned-pawn horizon regression (depth-1 without qsearch takes the
  poisoned pawn `d1d5`; with qsearch and at depth 3 it is rejected;
  resulting score +700 = queen vs two pawns).
- M1 core unchanged: fen 5 + movegen 10 + perft 6 = 21 tests (startpos
  perft 20/400/8902/197281 plus 5 reference positions).

## Baseline vs after M2

- Before (6559a7d): `cargo test --workspace` → 21 passed, 0 failed.
- After M2: 21 (core) + 19 (search) = 40 passed, 0 failed. No M1 test,
  source file, or historical report was modified.

## Bugs found by the new tests (all in test data, none in engine code)

1. Hand-written FENs where the *opponent* king was also in check
   (rejected by core validation) — fixed positions.
2. FEN rank slips (knight one rank off) producing losing instead of
   winning material — fixed positions; engine scores were correct.
3. A wrong assertion in the poisoned-pawn test (expected <500; correct
   material value is +700) — fixed assertion with explanation.
