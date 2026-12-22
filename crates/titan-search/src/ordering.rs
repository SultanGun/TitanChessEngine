//! Move ordering heuristics (M1: MVV-LVA style scoring only; killer/history
//! heuristics are M2 work in `docs/engine-design.md`).

use titan_core::{Move, PieceType, Position};

use titan_eval::material::piece_value;

/// Rough static ordering score: captures first (most valuable victim,
/// least valuable attacker), then promotions.
pub fn score_move(pos: &Position, mv: &Move) -> i32 {
    let mut score = 0i32;
    if mv.capture {
        let victim = if mv.en_passant {
            PieceType::Pawn
        } else {
            pos.piece_at(mv.to).map_or(PieceType::Pawn, |p| p.kind)
        };
        let attacker = pos.piece_at(mv.from).map_or(PieceType::Pawn, |p| p.kind);
        score += 10_000 + piece_value(victim) - piece_value(attacker) / 10;
    }
    if let Some(promo) = mv.promo {
        score += piece_value(promo);
    }
    score
}

/// Sort `moves` in place, best-first by [`score_move`].
pub fn order_moves(pos: &Position, moves: &mut [Move]) {
    moves.sort_by_key(|mv| std::cmp::Reverse(score_move(pos, mv)));
}

/// Order `moves` best-first, forcing `first` (matched by from/to/promotion)
/// to the front when present. Used at the root to try the previous
/// iteration's PV move first. No-op ordering (pure sort) when `first` is
/// `None`.
pub fn order_moves_with_first(pos: &Position, moves: &mut [Move], first: Option<Move>) {
    order_moves(pos, moves);
    if let Some(first) = first {
        if let Some(idx) = moves
            .iter()
            .position(|m| m.from == first.from && m.to == first.to && m.promo == first.promo)
        {
            if idx != 0 {
                moves.swap(0, idx);
            }
        }
    }
}
