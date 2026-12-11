//! Search entry points.
//!
//! M0/M1 intentionally contain **no** alpha-beta search. The only search
//! helper provided here is a depth-1 material-greedy move picker, present so
//! the protocol/WASM layers have a real (if weak) call to exercise. Real
//! search is M2 work — see `docs/roadmap.md`.

use titan_core::{generate_legal, Color, Move, Position};

use crate::ordering::order_moves;

/// Pick the legal move that leaves the best material balance for the side to
/// move after one ply (captures win material). Returns `None` when there are
/// no legal moves (checkmate or stalemate). This is a placeholder for
/// plumbing tests, not an engine search.
pub fn greedy_best_move(pos: &Position) -> Option<Move> {
    let mut moves = generate_legal(pos);
    if moves.is_empty() {
        return None;
    }
    order_moves(pos, &mut moves);
    let us = pos.side_to_move();
    let mut best: Option<(Move, i32)> = None;
    for mv in moves {
        let next = pos.make_move(&mv);
        let score = titan_eval::evaluate_white(&next);
        let score = if us == Color::White { score } else { -score };
        if best.is_none_or(|(_, s)| score > s) {
            best = Some((mv, score));
        }
    }
    best.map(|(mv, _)| mv)
}
