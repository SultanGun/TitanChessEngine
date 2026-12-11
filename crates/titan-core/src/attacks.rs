//! Attack tables and sliding-attack computation.
//!
//! Pawn/knight/king attacks are precomputed constant tables. Bishop/rook attacks
//! use a direct ray walk (correct for any occupancy, no magic bitboards in M1).

use crate::bitboard::{file_of, make_square, rank_of, square_bb, Bitboard};
use crate::pieces::{Color, PieceType};
use crate::position::Position;

pub const KNIGHT_ATTACKS: [Bitboard; 64] = build_leaper_attacks(&[
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
]);
pub const KING_ATTACKS: [Bitboard; 64] = build_leaper_attacks(&[
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
]);
/// `PAWN_ATTACKS[color][square]`: squares a pawn of `color` on `square` attacks.
pub const PAWN_ATTACKS: [[Bitboard; 64]; 2] = build_pawn_attacks();

const fn build_leaper_attacks(deltas: &[(i32, i32)]) -> [Bitboard; 64] {
    let mut table = [0u64; 64];
    let mut sq = 0u8;
    while sq < 64 {
        let file = (sq % 8) as i32;
        let rank = (sq / 8) as i32;
        let mut i = 0;
        while i < deltas.len() {
            let nf = file + deltas[i].0;
            let nr = rank + deltas[i].1;
            if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 {
                table[sq as usize] |= 1u64 << (nr * 8 + nf);
            }
            i += 1;
        }
        sq += 1;
    }
    table
}

const fn build_pawn_attacks() -> [[Bitboard; 64]; 2] {
    let mut table = [[0u64; 64]; 2];
    let mut sq = 0u8;
    while sq < 64 {
        let file = (sq % 8) as i32;
        let rank = (sq / 8) as i32;
        // White pawn attacks one rank up.
        if rank < 7 {
            if file > 0 {
                table[0][sq as usize] |= 1u64 << ((rank + 1) * 8 + (file - 1));
            }
            if file < 7 {
                table[0][sq as usize] |= 1u64 << ((rank + 1) * 8 + (file + 1));
            }
        }
        // Black pawn attacks one rank down.
        if rank > 0 {
            if file > 0 {
                table[1][sq as usize] |= 1u64 << ((rank - 1) * 8 + (file - 1));
            }
            if file < 7 {
                table[1][sq as usize] |= 1u64 << ((rank - 1) * 8 + (file + 1));
            }
        }
        sq += 1;
    }
    table
}

const BISHOP_DIRS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn sliding_attacks(square: u8, occupied: Bitboard, dirs: &[(i32, i32)]) -> Bitboard {
    let mut attacks = 0u64;
    let file = file_of(square) as i32;
    let rank = rank_of(square) as i32;
    for &(df, dr) in dirs {
        let mut nf = file + df;
        let mut nr = rank + dr;
        while (0..8).contains(&nf) && (0..8).contains(&nr) {
            let target = make_square(nf as u8, nr as u8);
            attacks |= square_bb(target);
            if occupied & square_bb(target) != 0 {
                break;
            }
            nf += df;
            nr += dr;
        }
    }
    attacks
}

#[inline]
pub fn knight_attacks_of(square: u8) -> Bitboard {
    KNIGHT_ATTACKS[square as usize]
}

#[inline]
pub fn king_attacks_of(square: u8) -> Bitboard {
    KING_ATTACKS[square as usize]
}

#[inline]
pub fn pawn_attacks_of(color: Color, square: u8) -> Bitboard {
    PAWN_ATTACKS[color.index()][square as usize]
}

#[inline]
pub fn bishop_attacks(square: u8, occupied: Bitboard) -> Bitboard {
    sliding_attacks(square, occupied, &BISHOP_DIRS)
}

#[inline]
pub fn rook_attacks(square: u8, occupied: Bitboard) -> Bitboard {
    sliding_attacks(square, occupied, &ROOK_DIRS)
}

#[inline]
pub fn queen_attacks(square: u8, occupied: Bitboard) -> Bitboard {
    bishop_attacks(square, occupied) | rook_attacks(square, occupied)
}

impl Position {
    /// Is `square` attacked by any piece of colour `by`?
    pub fn is_square_attacked(&self, square: u8, by: Color) -> bool {
        let occupied = self.combined();
        // Pawns: a `by` pawn attacks `square` iff `square` is in the pawn-attack
        // set of the reverse-colour pawn standing on `square`.
        if PAWN_ATTACKS[by.opposite().index()][square as usize] & self.piece_bb(by, PieceType::Pawn)
            != 0
        {
            return true;
        }
        if KNIGHT_ATTACKS[square as usize] & self.piece_bb(by, PieceType::Knight) != 0 {
            return true;
        }
        if KING_ATTACKS[square as usize] & self.piece_bb(by, PieceType::King) != 0 {
            return true;
        }
        if bishop_attacks(square, occupied)
            & (self.piece_bb(by, PieceType::Bishop) | self.piece_bb(by, PieceType::Queen))
            != 0
        {
            return true;
        }
        if rook_attacks(square, occupied)
            & (self.piece_bb(by, PieceType::Rook) | self.piece_bb(by, PieceType::Queen))
            != 0
        {
            return true;
        }
        false
    }

    /// Is `color`'s king currently in check?
    pub fn in_check(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(king_sq) => self.is_square_attacked(king_sq, color.opposite()),
            None => false,
        }
    }
}
