//! Cheap mobility: count of pseudo-legal destination squares for knights,
//! bishops, rooks and queens (core attack tables), own pieces excluded.
//! Symmetric counting cancels own-piece exclusion biases to first order.

use titan_core::{
    attacks::{bishop_attacks, knight_attacks_of, queen_attacks, rook_attacks},
    Color, PieceType, Position,
};

pub const MOBILITY_KNIGHT: i32 = 4;
pub const MOBILITY_BISHOP: i32 = 3;
pub const MOBILITY_ROOK: i32 = 2;
pub const MOBILITY_QUEEN: i32 = 1;

pub fn mobility(color: Color, pos: &Position) -> i32 {
    let own = pos.occupancy(color);
    let occ = pos.combined();
    let mut score = 0i32;
    for sq in titan_core::bitboard::squares(pos.piece_bb(color, PieceType::Knight)) {
        score += MOBILITY_KNIGHT * (knight_attacks_of(sq) & !own).count_ones() as i32;
    }
    for sq in titan_core::bitboard::squares(pos.piece_bb(color, PieceType::Bishop)) {
        score += MOBILITY_BISHOP * (bishop_attacks(sq, occ) & !own).count_ones() as i32;
    }
    for sq in titan_core::bitboard::squares(pos.piece_bb(color, PieceType::Rook)) {
        score += MOBILITY_ROOK * (rook_attacks(sq, occ) & !own).count_ones() as i32;
    }
    for sq in titan_core::bitboard::squares(pos.piece_bb(color, PieceType::Queen)) {
        score += MOBILITY_QUEEN * (queen_attacks(sq, occ) & !own).count_ones() as i32;
    }
    score
}
