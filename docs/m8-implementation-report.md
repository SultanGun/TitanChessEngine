# M8 implementation report — PGN intelligence & game review

Baseline `78f937a`. Verdict: **PASS**.

Delivered:
- `titan-core::pgn`: full PGN parser (headers, movetext, comments, NAGs,
  nested variations preserved, results, multi-game, typed offset errors)
  + authoritative replay (SAN matched against generated SAN of legal
  moves; FEN per ply; castling/ep/promotion/mate handled by core).
- WASM `parse_pgn_text`/`replay_pgn` + worker `REPLAY_PGN` + client
  `replayPgn`.
- `GameAnalysisRunner`: bounded sequential pipeline, cache, pause/
  resume/cancel, results by ply index.
- Classification (`lib/classify.ts`): mover-perspective loss, mate-aware,
  forced/unanalysed handling, documented thresholds.
- Review dashboard (`#review`): import (text/file), metadata, SAN move
  list with labels/comments, keyboard/click navigation, eval bar +
  clickable white-relative graph (grey = unanalysed), filters,
  exports (original byte-faithful, annotated, summary).

Verification: fmt/clippy 0 · cargo 100 · wasm/bindgen 0 · tsc/lint/
vitest 27 · build 0 · Chrome E2E review PASS + M5 20/20 regression.

Limitations: variations preserved but not replayed/analysed; `--`/`%`
rejected explicitly; IllegalSan offset currently reports ply (byte
offset of token not tracked — documented); cancel ≤ one depth slice.
Recommend M9 only after review.
