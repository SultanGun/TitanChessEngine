//! Quiescence search: at the nominal depth horizon, keep resolving captures
//! and promotions instead of trusting a static evaluation mid-tactic.
//!
//! Rules (see `docs/m2-search-design.md`):
//! - In check: no stand-pat; search *all* legal evasions. Checkmate (no
//!   legal moves) scores as mate. Stalemate scores 0.
//! - Not in check: stand-pat on the static evaluation is allowed. Stalemate
//!   (no legal moves at all) still scores 0, never the stand-pat value.
//! - Tactical moves = captures (incl. en passant) and promotions.
//! - Bounded by `MAX_PLY` and by the same node/time limits as main search.

use titan_core::{generate_legal, Move, Position};

use crate::alphabeta::{eval_counted, maybe_order, terminal_score, Searcher, MAX_PLY, SCORE_INF};

pub(crate) fn qsearch(
    s: &mut Searcher,
    pos: &Position,
    mut alpha: i32,
    beta: i32,
    ply: usize,
) -> i32 {
    s.on_node(true);
    if s.stopped {
        return 0;
    }
    if ply >= MAX_PLY - 1 {
        return eval_counted(s, pos);
    }

    let in_check = pos.in_check(pos.side_to_move());
    let legal = generate_legal(pos);
    if legal.is_empty() {
        return terminal_score(pos, ply);
    }

    if in_check {
        s.qnodes_in_check += 1;
        // No stand-pat: every evasion must be searched.
        let mut moves = legal;
        maybe_order(s, pos, &mut moves);
        let mut best = -SCORE_INF;
        for mv in &moves {
            let child = pos.make_move(mv);
            let score = -qsearch(s, &child, -beta, -alpha, ply + 1);
            if s.stopped {
                return best;
            }
            if score > best {
                best = score;
                if score > alpha {
                    alpha = score;
                    if alpha >= beta {
                        s.beta_cutoffs += 1;
                        break;
                    }
                }
            }
        }
        return best;
    }

    // Stand pat.
    let stand_pat = eval_counted(s, pos);
    if stand_pat >= beta {
        return stand_pat;
    }
    let mut best = stand_pat;
    if stand_pat > alpha {
        alpha = stand_pat;
    }

    let mut tactical: Vec<Move> = legal
        .into_iter()
        .filter(|mv| mv.capture || mv.promo.is_some())
        .collect();
    maybe_order(s, pos, &mut tactical);
    for mv in &tactical {
        let child = pos.make_move(mv);
        let score = -qsearch(s, &child, -beta, -alpha, ply + 1);
        if s.stopped {
            return best;
        }
        if score > best {
            best = score;
            if score > alpha {
                alpha = score;
                if alpha >= beta {
                    s.beta_cutoffs += 1;
                    break;
                }
            }
        }
    }
    best
}
