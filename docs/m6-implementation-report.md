# M6 implementation report — Engine intelligence upgrade

Baseline `52456cf`. Verdict: **PASS**.

Delivered:
- Evaluation (titan-eval): tapered PST, pawn structure
  (doubled/isolated/passed), mobility, bishop pair, phase-tapered king
  shield on unchanged material base. 8 feature tests. Deterministic,
  side-to-move convention preserved.
- Transposition table (titan-search): direct-mapped Zobrist table,
  Exact/Lower/Upper bounds, depth-preferred replacement, mate-score
  ply normalization, hash-move ordering, full-key validation; stats
  probes/hits/cutoffs/occupancy/eval_calls. Opt-in via
  `SearchLimits.tt_entries` (default 0 keeps all pre-M6 tests/
  behaviours identical); UCI `go` enables 1<<20.
- TT A/B benchmark (3 reps, medians): nodes −22%…−63%, identical
  scores/moves; no strength claim without self-play.

Files: `crates/titan-eval/src/{positional,pawns,mobility,king_safety,
evaluation}.rs` (+tests), `crates/titan-search/src/transposition.rs`
(rewrite), `alphabeta.rs`/`search.rs` integration + stats,
`examples/tt_bench.rs`, `tests/tt.rs`, protocol UCI tt opt-in, docs
`m6-{initial-audit,baseline-benchmarks,evaluation-design,
transposition-table-design,benchmark-report,test-report,
implementation-report}.md`. Two pre-existing tactic/eval assertions
updated with measured M6 values + comments (bare kings −10, startpos
d3 +64, poisoned pawn +659, promotion behaviour documented).

Verification: fmt/clippy 0 · cargo test 92 (perft unchanged) · wasm+
bindgen 0 · tsc/lint/vitest/build 0 · Chrome E2E 20/20 · UCI CLI
integration suite green inside workspace tests.

Limitations: weights untuned (published PST values; measured promotion
weakness at depth 2); no self-play/SPRT strength measurement; TT is
per-search (no persistence across `go` calls); immutable make_move
still caps NPS. Recommend M7 only after review.
