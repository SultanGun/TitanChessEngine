# M10.R2 responsive chessboard

Root cause: squares were fixed 44px (+18px rank coords + eval bar +
gaps ≈ 380px+) and the only shrink rule was a ≤900px *viewport* media
query — narrow extension side panels (which are not ≤900px viewports
in the same way) clipped the board.

Fix (shared CSS, all board consumers — training/play/review/sandbox):
container-type inline-size on `.board-col`; squares `flex: 1 1 0` with
`aspect-ratio: 1`, glyphs `clamp(14px, 8cqw, 30px)`, coordinates flex
with the grid; board width `min(100%, …)`; eval bar min-height lowered.
Verified in Chrome at 320/360/390/480px and desktop: 64 squares,
board ≤ viewport, no horizontal overflow, square proportions kept.
