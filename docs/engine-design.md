# Engine design (M1 core)

## Board representation

- Twelve `u64` bitboards: `piece_bb[color][kind]`, plus per-colour and
  combined occupancy bitboards cached on the position.
- Square indexing: `A1 = 0, B1 = 1, …, H8 = 63`; `file = sq % 8`,
  `rank = sq / 8` (rank 0 = rank 1). Bit `s` of a bitboard is square `s`.
- Game state: side to move, castling rights (4-bit mask `KQkq`), en-passant
  target square, halfmove clock, fullmove number, Zobrist key.

## FEN

Strict parser (4–6 fields; clocks default to `0 1` when omitted) with a
typed `FenError` — never a silent partial parse. `validate()` rejects
positions unreachable in legal play: missing/duplicate kings, >8 pawns or
>16 pieces per side, pawns on back ranks, adjacent kings, side-not-to-move
in check, castling rights without king/rook on home squares, and an
en-passant square whose double-pushed pawn is absent (or on the wrong rank).
Serialization is canonical 6-field FEN and round-trips the test corpus.

## Attacks

- Pawn/knight/king: precomputed `const` tables.
- Bishop/rook/queen: ray walk against occupancy (M1; no magic bitboards).
- `is_square_attacked` inverts pawn attacks via the opposite colour's pawn
  table; `in_check(color)` is "king square attacked by the opponent".

## Move generation

Pseudo-legal generation + legality filter: a move is legal iff the mover's
king is not attacked in the resulting position. This single rule correctly
covers absolute pins, discovered checks and en-passant pins (the captured
pawn is removed before the test). Castling additionally requires, at
generation time: rights, rook present, intervening squares empty, king not
in check and king's transit/destination squares unattacked.

`Position::make_move` (immutable) updates captures (incl. en passant),
promotions, castling rook movement, castling-rights erosion (king/rook
moves and rook captures), en-passant target, both clocks, side to move,
occupancies and the Zobrist key (recomputed from scratch in M1).

## Zobrist hashing

Fixed-seed SplitMix64 stream generated at compile time (deterministic across
platforms): `[color][kind][square]`, side-to-move, castling mask (16
entries), en-passant file. Incremental XOR updates are an M2 optimisation.

## Perft validation

`perft(pos, depth)` in `titan-core` counts legal-move-tree leaves. The suite
(`crates/titan-core/tests/perft.rs`) covers the start position (D1–D4:
20/400/8902/197281) and five reference positions exercising castling,
en passant (incl. pins), promotions, checks and pins. Expected counts live
only in tests; the engine computes every node.

## Search / evaluation (later milestones)

See `docs/roadmap.md`: alpha-beta with quiescence, transposition table
(keyed on the Zobrist key), iterative deepening and time management are M2;
`titan-search` currently provides move ordering (MVV-LVA-ish) and a depth-1
greedy placeholder only.
