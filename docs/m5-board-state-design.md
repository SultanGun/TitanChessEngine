# M5 board state & move history

`lib/history.ts` (pure, unit-tested):

- `GameHistory { rootFen, fens[], moves[], index }` — invariant:
  `fens[i+1]` results from applying UCI `moves[i]` to `fens[i]`;
  current FEN = `fens[index]`. The Rust engine is the authority that
  produces each resulting FEN (via worker `APPLY_MOVES`); the UI never
  computes legality itself — it only proposes UCI moves and renders the
  returned `PositionView` (board array, legal moves, SAN list, check/
  mate/stalemate flags).
- Undo/redo = index moves only (FENs are cached, no recomputation).
- Branching: `playMove` truncates `moves`/`fens` at `index` before
  appending — the obsolete future is discarded.
- Navigation (`goTo`, move-list clicks) re-derives the view from the
  root FEN + prefix moves through the worker, so the displayed board is
  always engine-produced.
- FEN import resets history to the imported root (validated first;
  invalid input preserves the current game). Export = current FEN
  (copy button uses clipboard API with graceful fallback).

SAN comes from the new Rust `titan-core::san` serializer (disambiguation
per FIDE rules, check/mate suffixes), surfaced in `PositionView.sanMoves`
and the move list; UCI remains the wire format everywhere.
