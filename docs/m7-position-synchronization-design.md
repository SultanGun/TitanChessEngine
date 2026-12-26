# M7 position synchronization design

`PositionSynchronizer` is the single writer of the current position.
Transitions: idle → received → validating → validated | rejected.
Rules:
- Source revisions must strictly increase (`<= lastRevision` dropped as
  stale).
- Validation is delegated to WASM (`validateFen` + `applyMoves` view);
  TS implements no legality. Async result applies only if its revision
  is still the newest submitted revision (stale completions dropped,
  counted).
- Canonical dedup: validated FEN equal to current → duplicatesDropped++,
  positionId restored to previous (no phantom advance).
- Rejection preserves the previous valid FEN and positionId, surfaces
  the typed error, increments rejected count.
- `reset()` returns to a clean idle state; the next submit re-syncs.
All state emissions are immutable snapshots to subscribers.
