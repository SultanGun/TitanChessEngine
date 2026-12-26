# M8 game replay design

Authoritative replay in Rust: each SAN token is matched against the
generated SAN of all legal moves from the legal move generator
(`generate_legal` + `move_to_san`); suffixes (+/#/!) are normalized for
matching but the canonical generated SAN is stored. Unmatched token →
`IllegalSan` diagnostic, replay stops, UI keeps the previous game.
Castling/en passant/promotions/check/mate/stalemate all flow through the
same core paths as perft-validated movegen. Output per ply: SAN, UCI,
resulting FEN, comment, NAGs. Navigation is index-based over the
replayed FEN list (deterministic; board always re-derived through the
worker `applyMoves` from root + prefix).
