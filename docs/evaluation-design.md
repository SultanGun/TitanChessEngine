# Evaluation design

## M1 (implemented)

Material-only static evaluation in centipawns, White perspective
(`evaluate_white`) and side-to-move perspective (`evaluate`):

| Piece | Value |
|-------|-------|
| Pawn  | 100 |
| Knight| 320 |
| Bishop| 330 |
| Rook  | 500 |
| Queen | 900 |
| King  | 20000 (sentinel only) |

## Planned (M2+)

In dependency order, each term added behind regression tests:

1. Piece-square tables (tapered middlegame/endgame).
2. Mobility and bishop-pair terms.
3. Pawn structure (passed, isolated, doubled pawns; candidate passers).
4. King safety (pawn shield, open files/ranks near the king).
5. Initiative/tempo and endgame scaling (e.g. insufficient material).

Module stubs (`positional.rs`, `mobility.rs`, `pawns.rs`, `king_safety.rs`)
already exist in `titan-eval` so the layout does not change when terms land.
Weights will be tuned by self-play/SPRT-style testing against the previous
version and documented with the chosen values; no term ships on intuition
alone.
