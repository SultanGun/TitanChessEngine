//! Board position: twelve piece bitboards plus game state.

use crate::bitboard::{square_bb, Bitboard};
use crate::movegen::generate_legal;
use crate::mv::{CastleSide, Move};
use crate::pieces::{Color, Piece, PieceType};

/// Castling-rights bit flags.
pub const CASTLE_WK: u8 = 1 << 0;
pub const CASTLE_WQ: u8 = 1 << 1;
pub const CASTLE_BK: u8 = 1 << 2;
pub const CASTLE_BQ: u8 = 1 << 3;

/// An immutable-by-convention chess position. `make_move` returns a new
/// `Position` instead of mutating in place (M1 design choice: correctness over
/// speed; an undo stack is planned for M2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// `piece_bb[color][kind]`.
    piece_bb: [[Bitboard; 6]; 2],
    /// Occupancy per colour and combined.
    occ: [Bitboard; 2],
    combined_bb: Bitboard,
    side: Color,
    castling: u8,
    ep_square: Option<u8>,
    halfmove_clock: u32,
    fullmove_number: u32,
    key: u64,
}

impl Position {
    pub fn empty() -> Position {
        Position {
            piece_bb: [[0; 6]; 2],
            occ: [0; 2],
            combined_bb: 0,
            side: Color::White,
            castling: 0,
            ep_square: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            key: 0,
        }
    }

    /// Build a position from raw parts and compute occupancy + Zobrist key.
    /// Used by FEN parsing; validity is the caller's responsibility
    /// (see `fen::validate`).
    pub fn from_parts(
        piece_bb: [[Bitboard; 6]; 2],
        side: Color,
        castling: u8,
        ep_square: Option<u8>,
        halfmove_clock: u32,
        fullmove_number: u32,
    ) -> Position {
        let mut pos = Position {
            piece_bb,
            occ: [0; 2],
            combined_bb: 0,
            side,
            castling,
            ep_square,
            halfmove_clock,
            fullmove_number,
            key: 0,
        };
        pos.refresh_occupancy();
        pos.key = pos.compute_key();
        pos
    }

    pub(crate) fn refresh_occupancy(&mut self) {
        self.occ = [0; 2];
        for color in [Color::White, Color::Black] {
            let mut bb = 0u64;
            for kind in PieceType::ALL {
                bb |= self.piece_bb[color.index()][kind.index()];
            }
            self.occ[color.index()] = bb;
        }
        self.combined_bb = self.occ[0] | self.occ[1];
    }

    pub fn piece_bb(&self, color: Color, kind: PieceType) -> Bitboard {
        self.piece_bb[color.index()][kind.index()]
    }

    pub fn occupancy(&self, color: Color) -> Bitboard {
        self.occ[color.index()]
    }

    pub fn combined(&self) -> Bitboard {
        self.combined_bb
    }

    /// All piece bitboards (for validation / evaluation code).
    pub fn all_piece_bb(&self) -> [[Bitboard; 6]; 2] {
        self.piece_bb
    }

    pub fn side_to_move(&self) -> Color {
        self.side
    }

    /// Alias used internally by hashing code.
    pub(crate) fn side(&self) -> Color {
        self.side
    }

    pub fn castling_rights(&self) -> u8 {
        self.castling
    }

    pub fn en_passant_square(&self) -> Option<u8> {
        self.ep_square
    }

    pub fn halfmove_clock(&self) -> u32 {
        self.halfmove_clock
    }

    pub fn fullmove_number(&self) -> u32 {
        self.fullmove_number
    }

    pub fn zobrist_key(&self) -> u64 {
        self.key
    }

    pub fn piece_at(&self, square: u8) -> Option<Piece> {
        let bb = square_bb(square);
        for color in [Color::White, Color::Black] {
            for kind in PieceType::ALL {
                if self.piece_bb[color.index()][kind.index()] & bb != 0 {
                    return Some(Piece::new(color, kind));
                }
            }
        }
        None
    }

    /// Square of `color`'s king, or `None` if absent (only for invalid positions).
    pub fn king_square(&self, color: Color) -> Option<u8> {
        let bb = self.piece_bb(color, PieceType::King);
        if bb == 0 {
            None
        } else {
            Some(bb.trailing_zeros() as u8)
        }
    }

    fn clear_square(&mut self, color: Color, kind: PieceType, square: u8) {
        self.piece_bb[color.index()][kind.index()] &= !square_bb(square);
    }

    fn set_square(&mut self, color: Color, kind: PieceType, square: u8) {
        self.piece_bb[color.index()][kind.index()] |= square_bb(square);
    }

    /// Apply `mv` (which must be legal in this position) and return the
    /// resulting position. Legality is *not* checked here.
    pub fn make_move(&self, mv: &Move) -> Position {
        let mut next = self.clone();
        let us = self.side;
        let them = us.opposite();
        let moving = self
            .piece_at(mv.from)
            .expect("make_move: no piece on from-square");
        debug_assert_eq!(moving.color, us);

        // Capture handling.
        if mv.en_passant {
            next.clear_square(them, PieceType::Pawn, captured_sq_from(mv, us));
        } else if mv.capture {
            if let Some(captured) = self.piece_at(mv.to) {
                next.clear_square(captured.color, captured.kind, mv.to);
            }
        }

        // Move the piece (replacing it on promotion).
        next.clear_square(us, moving.kind, mv.from);
        let placed_kind = mv.promo.unwrap_or(moving.kind);
        next.set_square(us, placed_kind, mv.to);

        // Castling: also move the rook.
        if let Some(side) = mv.castle {
            let (rook_from, rook_to) = match (us, side) {
                (Color::White, CastleSide::KingSide) => (7u8, 5u8), // h1 -> f1
                (Color::White, CastleSide::QueenSide) => (0u8, 3u8), // a1 -> d1
                (Color::Black, CastleSide::KingSide) => (63u8, 61u8), // h8 -> f8
                (Color::Black, CastleSide::QueenSide) => (56u8, 59u8), // a8 -> d8
            };
            next.clear_square(us, PieceType::Rook, rook_from);
            next.set_square(us, PieceType::Rook, rook_to);
        }

        // Castling rights: king move loses both; rook move/capture on a home
        // rook square loses the matching right.
        if moving.kind == PieceType::King {
            next.castling &= !(home_rights(us));
        }
        next.castling &= !rights_for_square(mv.from);
        next.castling &= !rights_for_square(mv.to);

        // En-passant target square after a double push.
        next.ep_square = if mv.double_push {
            Some((mv.from + mv.to) / 2)
        } else {
            None
        };

        // Clocks.
        let is_pawn_move = moving.kind == PieceType::Pawn;
        next.halfmove_clock = if is_pawn_move || mv.capture {
            0
        } else {
            self.halfmove_clock + 1
        };
        next.fullmove_number = self.fullmove_number + u32::from(us == Color::Black);

        next.side = them;
        next.refresh_occupancy();
        next.key = next.compute_key();
        next
    }

    /// Find the legal move matching UCI notation `uci` in this position.
    pub fn find_move_uci(&self, uci: &str) -> Option<Move> {
        let (from, to, promo) = Move::parse_uci(uci)?;
        generate_legal(self)
            .into_iter()
            .find(|m| m.from == from && m.to == to && m.promo == promo)
    }
}

fn captured_sq_from(mv: &Move, us: Color) -> u8 {
    if us == Color::White {
        mv.to - 8
    } else {
        mv.to + 8
    }
}

const fn home_rights(color: Color) -> u8 {
    match color {
        Color::White => CASTLE_WK | CASTLE_WQ,
        Color::Black => CASTLE_BK | CASTLE_BQ,
    }
}

/// Castling right(s) lost when a rook leaves (or is captured on) `square`.
const fn rights_for_square(square: u8) -> u8 {
    match square {
        7 => CASTLE_WK,  // h1
        0 => CASTLE_WQ,  // a1
        63 => CASTLE_BK, // h8
        56 => CASTLE_BQ, // a8
        _ => 0,
    }
}
