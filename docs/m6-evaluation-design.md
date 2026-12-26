# M6 evaluation design

Deterministic static evaluation in centipawns. `evaluate` = side-to-move
perspective; `evaluate_white` = White-relative (unchanged API).

Terms (all small cp adjustments on top of material — no double-counting):
- Material (unchanged values; king sentinel 20000 cancels).
- Tapered piece-square tables (mg/eg, phase 0..24 from non-pawn material
  N/B=1,R=2,Q=4). White tables from White's view, Black mirrored (`sq^56`).
- Pawn structure: doubled −12/extra, isolated −10, passed bonus by
  advancement [5,10,20,35,60,100].
- Mobility: knight ×4, bishop ×3, rook ×2, queen ×1 per attack square
  (own-piece destinations excluded both sides).
- Bishop pair +30.
- King shield: +8 per own pawn directly in front of king, tapered by
  middlegame phase weight.

Known tuning weakness (measured, documented): at depth 2 in bare
K–P vs K endings the king endgame PST rewards centralisation over
promoting on the spot (see test-report). Weights are untuned published
values, deliberately not claimed optimal; no strength claim is made from
unit tests — only behavioural unit tests per feature.
