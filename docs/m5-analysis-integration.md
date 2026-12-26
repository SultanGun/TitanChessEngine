# M5 analysis integration

Unchanged M4 pipeline (worker chunked per-depth, requestIds, stale
rejection in client). M5 UI wiring:

- Analysis always targets the **currently displayed** FEN
  (`history.fens[index]`). Any position change (move, undo/redo,
  navigation, FEN load) calls `invalidateAnalysis`: cancels the worker
  search, clears progress/result/graph/PV-preview. The client/worker
  requestId machinery additionally drops any late result, and App
  double-checks `analysisFenRef` before rendering a result.
- Completed-iteration PROGRESS events feed both the readout and the
  eval graph (one point per completed depth, white-relative cp via
  `lib/eval.toWhiteScore`; mate saturates to ±600 for plotting).
  Position changes reset the graph — no fabricated history.
- PV preview applies the PV moves through `APPLY_MOVES` into a preview
  board only; the authoritative history/FEN is untouched (toggle off
  restores). Preview never writes history.
- Eval bar: white-relative (sign flips with side-to-move so it never
  reverses meaning), tanh clamp to [−1500,1500] cp, mate → 0.98/0.02,
  neutral 0.5 when no evaluation. Labels state material-only basis.
- Cancellation latency is bounded by one depth slice (M4 design),
  surfaced in UI as the "Stopping…" status.
