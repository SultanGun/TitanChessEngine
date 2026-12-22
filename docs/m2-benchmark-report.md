# M2 benchmark report

## Methodology

- Harness: `crates/titan-search/examples/search_bench.rs`
  (`cargo run --release -p titan-search --example search_bench`), flushed CSV
  per row. Fixed suite, fixed depth, quiescence on, uncapped nodes/time —
  cell-for-cell identical limits for ordering on vs off.
- Node counts are deterministic (same code + same limits ⇒ same counts).
  Wall times/NPS are single-run measurements on this machine only; treat
  them as indicative, node counts as the reproducible result.
- Machine: AMD Ryzen 5 PRO 5650U (12 logical), Windows 10.0.26300,
  rustc/cargo 1.100.1 windows-gnu, release profile (opt-3, thin LTO).
- No Elo claims. No cross-machine comparisons.

## Raw results (final run, ordering comparison)

| position | depth | ord | best | score | nodes | qnodes | total | cutoffs | ratio | ms | nps | PV |
|----------|-------|-----|------|-------|-------|--------|-------|---------|-------|----|-----|----|
| startpos | 4 | on  | a2a3 | 0 | 2014 | 1609 | 3623 | 639 | 0.1764 | 4.6 | 792311 | a2a3 a7a6 b2b3 a6a5 |
| startpos | 4 | off | a2a3 | 0 | 2018 | 1655 | 3673 | 659 | 0.1794 | 4.4 | 836712 | a2a3 a7a6 b2b3 a6a5 |
| kiwipete | 2 | on  | e2a6 | 10 | 182 | 10235 | 10417 | 2447 | 0.2349 | 32.5 | 320598 | e2a6 b4c3 |
| kiwipete | 2 | off | e2a6 | 10 | 406 | 344895061 | 344895467 | 102236600 | 0.2964 | 1038605.8 | 332075 | e2a6 b4c3 |
| kiwipete-d3 | 3 | on | e2a6 | 10 | 2736 | 27776 | 30512 | 6056 | 0.1985 | 100.0 | 305248 | e2a6 b4c3 b2c3 |
| pos3 | 4 | on  | b4f4 | 100 | 1171 | 1766 | 2937 | 552 | 0.1879 | 3.7 | 790579 | b4f4 h4g3 f4c4 g3g2 |
| pos3 | 4 | off | b4f4 | 100 | 4493 | 11590 | 16083 | 3853 | 0.2396 | 20.1 | 801773 | b4f4 h4g3 f4c4 d6d5 |
| pos4 | 2 | on  | c4c5 | -500 | 60 | 3379 | 3439 | 743 | 0.2161 | 10.0 | 345635 | c4c5 b6c5 |
| pos4 | 2 | off | c4c5 | -500 | 118 | 9554007 | 9554125 | 3029164 | 0.3171 | 25429.9 | 375704 | c4c5 b6c5 |

## Comparison (ordering on vs off, same positions/limits)

- **Scores and best moves identical** in every compared cell — ordering
  changes speed only, never the result (as required).
- startpos d4: 3,623 vs 3,673 nodes (1.4% fewer) — noise-level.
- kiwipete d2: **10,417 vs 344,895,467 nodes (~33,000× fewer)** with
  ordering; wall time 32 ms vs 1,038,606 ms.
- pos3 d4: 2,937 vs 16,083 nodes (~5.5× fewer).
- pos4 d2: 3,439 vs 9,554,125 nodes (~2,800× fewer).

The huge Kiwipete/pos4 effects come almost entirely from quiescence:
without capture-first ordering, qsearch explores losing capture sequences
deep into check-evasion trees before alpha prunes them; with MVV-LVA the
best capture is tried first and the window closes fast. This is a
node-count fact on these positions/limits, reproducible by rerunning the
example — not a strength claim.

## Incidents during measurement (kept honest)

- The first full-suite run (incl. ordering-off Kiwipete d4) exceeded a
  20-minute tool budget and was abandoned; ordering-off Kiwipete d3
  exceeded 10 minutes. Both were cut from the suite and are documented
  here and in the example's doc comment. `kiwipete-d3` ordering-on
  (30,512 nodes) is retained as the depth-3 data point.
- NPS varies run to run (e.g. startpos-on: 594k / 529k / 792k across
  runs) — small searches are timer-noise dominated. Node counts were
  bit-identical across all runs.

## Limitations

- Bench machine is modest and timing is single-run; no repetitions/median.
- Immutable `make_move` caps NPS around 0.3–0.8M; future make/unmake will
  change every number here (rerun before quoting).
