//! Move representation.

use crate::bitboard::{parse_square_name, square_name};
use crate::pieces::PieceType;

/// Which side castling a move represents, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastleSide {
    KingSide,
    QueenSide,
}

/// An (always pseudo-legal at construction) chess move.
///
/// `capture` / `en_passant` / `double_push` are classification flags set by the
/// move generator; `Position::make_move` trusts them but recomputes the captured
/// piece from the board. Promotion moves carry `promo = Some(kind)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promo: Option<PieceType>,
    pub capture: bool,
    pub double_push: bool,
    pub en_passant: bool,
    pub castle: Option<CastleSide>,
}

impl Move {
    pub const fn new(from: u8, to: u8) -> Move {
        Move {
            from,
            to,
            promo: None,
            capture: false,
            double_push: false,
            en_passant: false,
            castle: None,
        }
    }

    pub const fn promotion(from: u8, to: u8, promo: PieceType, capture: bool) -> Move {
        Move {
            from,
            to,
            promo: Some(promo),
            capture,
            double_push: false,
            en_passant: false,
            castle: None,
        }
    }

    /// UCI notation: `e2e4`, `e7e8q` (castling is the king move, e.g. `e1g1`).
    pub fn to_uci(&self) -> String {
        let mut s = String::with_capacity(5);
        s.push_str(&square_name(self.from));
        s.push_str(&square_name(self.to));
        if let Some(promo) = self.promo {
            s.push(promo.fen_char().to_ascii_lowercase());
        }
        s
    }

    /// Parse the coordinate part of a UCI move (`e2e4` / `e7e8q`).
    /// Returns `(from, to, promo)`; promotion letter is matched case-insensitively.
    pub fn parse_uci(text: &str) -> Option<(u8, u8, Option<PieceType>)> {
        let bytes = text.as_bytes();
        if bytes.len() != 4 && bytes.len() != 5 {
            return None;
        }
        let from = parse_square_name(&text[0..2])?;
        let to = parse_square_name(&text[2..4])?;
        let promo = if bytes.len() == 5 {
            Some(match bytes[4].to_ascii_lowercase() {
                b'q' => PieceType::Queen,
                b'r' => PieceType::Rook,
                b'b' => PieceType::Bishop,
                b'n' => PieceType::Knight,
                _ => return None,
            })
        } else {
            None
        };
        Some((from, to, promo))
    }
}
