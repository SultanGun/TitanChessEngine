# M2.R1 audit report

Baseline `629ea49` verified (branch `main`, clean tree at audit start).
All M2 sources and reports read; baseline `cargo test --workspace`
re-executed: **40 passed, 0 failed** before any change.

## Critical benchmark investigation — RESOLVED (legitimate, explained)

Ordering-off Kiwipete d2 = 344.9M nodes vs ordering-on 10,417 is **not** a
counting or configuration bug. Isolation (capped diagnostic, numbers in
`m2r1-benchmark-reproduction.md`):

- No quiescence: 503 nodes total. The blow-up is 100% quiescence-side.
- Ordering-off burns ≥99.99% of any budget in `qnodes` (main-search nodes
  stay at 1–2), 10–15% of them in-check evasions.
- Mechanism: qsearch in-check nodes must search *all* evasions (no
  stand-pat — correct). Without ordering, losing evasions are tried first
  and each spawns deep capture-chain subtrees; alpha-beta only prunes
  after a strong move raises alpha. MVV-LVA tries the strongest
  capture/evasion first, so cutoffs fire immediately.
- Scores/best moves are identical wherever both modes complete
  (startpos d4, pos3 d4 — verified in R1 runs). Depth semantics, limits
  and counting are identical; the only intended difference is move order.

## Quiescence safety — PASS with documented limitations

- Stand-pat only when not in check AND at least one legal move exists
  (stalemate scores 0 via the legal-empty check). In-check: no stand-pat,
  all evasions (mate detected at depth 1 — regression test A4).
- Terminates: bounded by MAX_PLY (128) structurally and by node/time
  limits operationally. Perpetual-check positions (no repetition rule in
  core) can revisit states — qsearch will happily re-expand them until a
  limit stops it. That is a *strength/termination-cost* limitation of
  missing draw rules, not a correctness defect: limits always fire
  (test A1). Scores at the MAX_PLY cap fall back to static eval of an
  in-check position — a known, documented inaccuracy (eval has no
  in-check term); it cannot occur below ply 127 and node caps bind long
  before in any tested position.
- Captures incl. en passant and all promotions are tactical (test A5).

## Timeout / iterative deepening — PASS

- Node limit respected exactly: visited `total_nodes() <= max_nodes`
  (test A7 for caps 1/7/100/5000). Time limit polled every 2048 nodes;
  a 5 ms deadline returned within milliseconds with a legal move (A6).
- Last completed iteration preserved; stopped iterations discarded
  (existing M2 test + R1 capped bench cells show completed=0 with the
  legal fallback move and empty PV).

## Reference validation — PASS with noted shared-assumption risk

The in-test reference negamax shares only `titan-core` movegen and
`titan-eval` (not `titan-search` code): it cannot catch a core/eval bug,
but it is independent of alpha-beta/PV/ordering logic, which is what the
equivalence claim covers. Tactical tests use hand-verified chess facts
(mates, poisoned pawn), not engine output. Residual risk accepted and
documented; core is separately perft-validated (21 M1 tests rerun green).

## Additional source audit

- `transposition.rs`: **placeholder (doc-only), no TT exists.** No code
  claims TT functionality anywhere (module doc says so explicitly).
- Overflow: scores bounded by ±(SCORE_MATE) ≪ i32::MAX; material max
  ≈ 2×(8×100+2×320+2×330+2×500+900) ≈ 8k ≪ bounds; negation of
  SCORE_INF (2,000,000) is safe; `SCORE_MATE - ply` with ply ≤ 128 safe.
  No overflow path found.
- PV corruption: triangular table only snapshotted after completed
  iterations; root PV head == best move asserted in tests; stopped
  searches expose empty PV.
- `mate_in_plies()`: `score.abs()` on i32::MIN impossible (scores are
  bounded); mate threshold `SCORE_MATE - MAX_PLY` correct.

## Confirmed defects found & fixed (see remediation report)

1. Benchmark harness: uncapped ordering-off cells made full-suite
   reproduction take ~26 min (effectively blocking audit). Fixed with
   documented node caps (results remain honest NodeLimit cells).
2. Missing diagnostic: no way to attribute qsearch cost to in-check
   nodes. Added `SearchStats.qnodes_in_check` (additive, non-breaking).
3. Test-data errors in the new R1 tests (wrong FEN ranks) — fixed in
   tests only; no engine defect.

No search-correctness defect was confirmed. All M1 tests still pass.
