//! Top-level evaluation (M6): material + tapered PST + pawn structure +
//! mobility + bishop pair + king shield. Deterministic, side-to-move
//! perspective via [`evaluate`]; White-relative via [`evaluate_white`].

use titan_core::{Color, PieceType, Position};

use crate::king_safety::king_shield;
use crate::material::material_score_white;
use crate::mobility::mobility;
use crate::pawns::pawn_structure;
use crate::positional::{pst_value, tables};

pub const BISHOP_PAIR_BONUS: i32 = 30;

/// Non-pawn material phase units (N=1,B=1,R=2,Q=4), max 24.
pub const MAX_PHASE: i32 = 24;

pub fn phase(pos: &Position) -> i32 {
    let mut p = 0i32;
    for color in [Color::White, Color::Black] {
        p += pos.piece_bb(color, PieceType::Knight).count_ones() as i32;
        p += pos.piece_bb(color, PieceType::Bishop).count_ones() as i32;
        p += 2 * pos.piece_bb(color, PieceType::Rook).count_ones() as i32;
        p += 4 * pos.piece_bb(color, PieceType::Queen).count_ones() as i32;
    }
    p.min(MAX_PHASE)
}

fn pst_score(color: Color, pos: &Position, phase: i32) -> i32 {
    let white = color == Color::White;
    let mut s = 0i32;
    for kind in PieceType::ALL {
        let (mg, eg) = tables(kind.index());
        for sq in titan_core::bitboard::squares(pos.piece_bb(color, kind)) {
            s += pst_value(mg, eg, phase, MAX_PHASE, sq, white);
        }
    }
    s
}

/// Static evaluation from White's perspective, in centipawns.
pub fn evaluate_white(pos: &Position) -> i32 {
    let ph = phase(pos);
    let mut score = material_score_white(pos);

    score += pst_score(Color::White, pos, ph);
    score -= pst_score(Color::Black, pos, ph);

    // Pawn structure (colour-perspective scores, flipped for Black).
    score += pawn_structure(Color::White, pos);
    score -= pawn_structure(Color::Black, pos);

    // Mobility.
    score += mobility(Color::White, pos);
    score -= mobility(Color::Black, pos);

    // Bishop pair.
    if pos.piece_bb(Color::White, PieceType::Bishop).count_ones() >= 2 {
        score += BISHOP_PAIR_BONUS;
    }
    if pos.piece_bb(Color::Black, PieceType::Bishop).count_ones() >= 2 {
        score -= BISHOP_PAIR_BONUS;
    }

    // King shield, tapered toward the endgame (mg weight).
    let shield_w = ph;
    score += king_shield(Color::White, pos) * shield_w / MAX_PHASE.max(1);
    score -= king_shield(Color::Black, pos) * shield_w / MAX_PHASE.max(1);

    score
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
