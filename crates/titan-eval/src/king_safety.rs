//! King safety: pawn shield in front of the king (middlegame-weighted by
//! the caller's phase taper).

use titan_core::{bitboard::rank_of, Color, PieceType, Position};

/// Shield bonus per own pawn on the squares directly in front of the king.
pub const SHIELD_PER_PAWN: i32 = 8;

pub fn king_shield(color: Color, pos: &Position) -> i32 {
    let Some(king_sq) = pos.king_square(color) else {
        return 0;
    };
    let kr = rank_of(king_sq) as i32;
    let kf = titan_core::bitboard::file_of(king_sq) as i32;
    let shield_rank = if color == Color::White {
        kr + 1
    } else {
        kr - 1
    };
    if !(0..8).contains(&shield_rank) {
        return 0;
    }
    let pawns = pos.piece_bb(color, PieceType::Pawn);
    let mut n = 0i32;
    for df in -1..=1i32 {
        let f = kf + df;
        if (0..8).contains(&f) {
            let sq = (shield_rank * 8 + f) as u8;
            if pawns & titan_core::bitboard::square_bb(sq) != 0 {
                n += 1;
            }
        }
    }
    SHIELD_PER_PAWN * n
}
