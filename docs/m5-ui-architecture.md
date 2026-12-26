# M5 UI architecture

```
App.tsx (composition + engine lifecycle wiring)
├─ components/board/Board.tsx        8×8 grid, click + HTML5 drag,
│                                    highlights (selected/legal/last/check),
│                                    coordinates, orientation, a11y labels
├─ components/board/PromotionDialog.tsx  modal q/r/b/n picker (no auto-queen)
├─ components/history/MoveList.tsx   numbered SAN pairs, navigate-on-click
├─ components/evaluation/EvalBar.tsx vertical white-relative bar + label
├─ components/analysis/EvalGraph.tsx SVG of completed-iteration scores
├─ lib/history.ts                    pure GameHistory model (immutable)
└─ lib/eval.ts                       perspective conversion + tanh clamp
```

State domains are separated: board/history (`lib/history`), interaction
(selected square / pending promotion in App), engine lifecycle
(`WorkerEngineClient` status), search results (progress/result/graph),
UI prefs (orientation). No global store; hooks own lifecycle
(`useEffect` creates + disposes the client exactly once under
StrictMode-safe cleanup).

Styling: hand-rolled dark CSS in `styles/main.css` (design tokens at
`:root`), no design-system dependency. Desktop flex row (board + side
column), ≤900px single column, board squares scale to viewport.
Accessibility: buttons everywhere (keyboard-focusable squares with
`aria-label="e2 P"`), `aria-live` status line, `role=meter` eval bar,
visible `:focus-visible` outlines, color-independent cues (dot for legal
empty squares + ring highlights).
