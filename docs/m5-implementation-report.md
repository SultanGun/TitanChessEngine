# M5 implementation report — Interactive chess analysis UI

Baseline `165b728`. Verdict: **PASS**.

Delivered:
- Rust: `titan-core::san` serializer (FIDE disambiguation, castling,
  promotion, +/# suffixes; 4 unit tests) and `titan-wasm::apply_moves`
  (authoritative legal-move application returning board/legal/SAN/
  check/mate/stalemate JSON). No TS chess rules duplicated.
- Frontend: interactive 8×8 board (click + drag-and-drop, selected/
  legal/last-move/check highlights, coordinates, orientation flip,
  promotion modal with explicit piece choice), pure immutable history
  model (undo/redo/branch/navigate/reset), SAN move list with current-
  move highlight + click navigation, FEN import (validated, preserves
  position on error) / export / copy, engine panel (status, depth/node
  controls, start/stop, progress, bestmove, honest material-eval
  readout in both white-relative bar and raw side-to-move cp), PV
  preview toggle (history untouched), completed-iteration eval graph
  (reset on position change), dark responsive CSS (single-column
  ≤900px), accessibility (focusable squares with aria-labels, live
  status region, meter role).

Files created: `crates/titan-core/src/san.rs`, frontend components under
`src/components/{board,history,evaluation,analysis}`, `src/lib/{history,
eval}.ts`, `apps/web/tests/history.test.ts`, docs `m5-{initial-audit,
ui-architecture,board-state-design,analysis-integration,test-report,
implementation-report}.md`. Modified: `titan-core/lib.rs`,
`titan-wasm/lib.rs`, worker protocol+engine-worker, engine-client,
`App.tsx`, `main.css`, `eslint.config.js` (documented TS excludes).

Verification: fmt/clippy 0 · cargo test 79 · wasm+bindgen 0 · tsc/lint/
vitest 13 · prod build 0 · Chrome E2E 20/20 with screenshot evidence.

Limitations: cancel latency ≤ one depth slice (M4-inherent); eval is
material-only (labelled); no clocks/books/multi-PV; glyph rendering
depends on system chess fonts (fallback acceptable); E2E is a bounded
CDP script, not Playwright. Recommend M6 only after review.
