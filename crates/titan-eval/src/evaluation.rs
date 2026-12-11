//! Top-level evaluation entry point.

use titan_core::{Color, Position};

use crate::material::material_score_white;

/// Static evaluation from White's perspective, in centipawns.
/// Positive favours White. M1: material only.
pub fn evaluate_white(pos: &Position) -> i32 {
    material_score_white(pos)
}

/// Static evaluation from the side-to-move's perspective, in centipawns.
pub fn evaluate(pos: &Position) -> i32 {
    let white = evaluate_white(pos);
    if pos.side_to_move() == Color::White {
        white
    } else {
        -white
    }
}
