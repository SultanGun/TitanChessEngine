//! Material evaluation (M1 baseline; positional terms arrive in M2+).

use titan_core::{Color, PieceType, Position};

/// Material values in centipawns. The king has no material value in search
/// terms; a large sentinel is used only so malformed counts stay visible.
pub const VALUE_PAWN: i32 = 100;
pub const VALUE_KNIGHT: i32 = 320;
pub const VALUE_BISHOP: i32 = 330;
pub const VALUE_ROOK: i32 = 500;
pub const VALUE_QUEEN: i32 = 900;
pub const VALUE_KING: i32 = 20_000;

pub const fn piece_value(kind: PieceType) -> i32 {
    match kind {
        PieceType::Pawn => VALUE_PAWN,
        PieceType::Knight => VALUE_KNIGHT,
        PieceType::Bishop => VALUE_BISHOP,
        PieceType::Rook => VALUE_ROOK,
        PieceType::Queen => VALUE_QUEEN,
        PieceType::King => VALUE_KING,
    }
}

/// Material balance from White's perspective, in centipawns.
pub fn material_score_white(pos: &Position) -> i32 {
    let mut score = 0i32;
    for kind in PieceType::ALL {
        let v = piece_value(kind);
        score += v * pos.piece_bb(Color::White, kind).count_ones() as i32;
        score -= v * pos.piece_bb(Color::Black, kind).count_ones() as i32;
    }
    score
}
