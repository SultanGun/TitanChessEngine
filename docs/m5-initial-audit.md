# M5 initial audit

Baseline `165b728` verified, tree clean. Baseline re-executed:
`cargo test --workspace` → 75 passed; web vitest → 5 passed.

## Current frontend

- `App.tsx`: single text analysis screen (FEN input, depth/nodes,
  start/stop, result text). No board, no history state.
- `WorkerEngineClient`: init/validateFen/analyze/cancel/dispose,
  monotonic requestIds, stale-drop, status machine. Reused as-is.
- Worker protocol already supports per-depth PROGRESS (completed
  iterations) → usable directly for eval graph + PV preview data.
- WASM exports: init/validate_fen/analyze/analyze_step. **Missing for
  M5:** (a) apply a UCI move sequence authoritatively and report the
  resulting position + legal moves + SAN list; (b) SAN serializer.
  Both are minimal additions (below); no TS chess logic is introduced.
- State: all React `useState` in App. M5 introduces a pure, testable
  history model module (`lib/history.ts`) + hooks.

## Plan

1. `titan-core`: `san.rs` (standard algebraic notation: disambiguation,
   captures, castling, promotion, check/mate suffix) with unit tests.
2. `titan-wasm`: `apply_moves(fen, moves_json)` → JSON {fen, legalMoves,
   san[], sideToMove, inCheck, isMate, isStalemate} or structured error;
   worker message `APPLY_MOVES`.
3. UI: board component (click + HTML5 drag, highlights, orientation,
   promotion dialog, coordinates, a11y labels), history model
   (undo/redo/branch/navigate), move list (SAN), FEN panel (import/
   export/copy), analysis panel (status/depth/eval-mate/nodes/nps/time/
   PV + preview), vertical white-relative eval bar (cp clamp + mate),
   eval graph (completed-iteration points, reset on position change),
   dark premium CSS, responsive breakpoints.
4. Tests: vitest unit (history model, eval conversion, SAN via wasm
   contract fixtures), component-ish tests via DOM-less logic where
   possible + real Chrome E2E covering the 20 scenarios (bounded CDP).
