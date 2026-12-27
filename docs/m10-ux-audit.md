# M10 UX audit

Checked: loading state ("Loading engine…"), empty states (no moves /
no search data), error surfaces (FEN/PGN/worker/storage), invalid FEN
preserves position with message, invalid PGN shows typed error and
preserves loaded game, long analysis shows progress + stop, worker
failure recovers (scheduler recreates client; M7 tests), mate display
(`mate ±N` distinct from cp), mobile single-column ≤900px no
horizontal overflow (measured 390px), focus-visible outlines present.

Genuine issue found & fixed: none requiring redesign. Minor: `nps 0`
on sub-ms iterations (cosmetic, documented). Keyboard: all controls are
native buttons/inputs; board squares are buttons with aria-labels.
