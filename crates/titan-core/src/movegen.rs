//! Legal move generation.
//!
//! Strategy (M1): generate pseudo-legal moves, then keep only those whose
//! resulting position does not leave the mover's king in check. Castling is
//! the exception: it is only generated when the king is not in check and does
//! not pass through an attacked square, because "make then test" alone would
//! not catch the transit square. This correctly handles absolute pins,
//! discovered checks and en-passant pins without special cases.

use crate::attacks::{
    bishop_attacks, king_attacks_of, knight_attacks_of, queen_attacks, rook_attacks,
};
use crate::bitboard::{file_of, rank_of, square_bb, squares, Bitboard};
use crate::mv::{CastleSide, Move};
use crate::pieces::{Color, PieceType};
use crate::position::{Position, CASTLE_BK, CASTLE_BQ, CASTLE_WK, CASTLE_WQ};

/// Generate all pseudo-legal moves for the side to move (king safety not yet
/// enforced except for castling transit rules).
pub fn generate_pseudo(pos: &Position) -> Vec<Move> {
    let mut moves = Vec::with_capacity(64);
    generate_pseudo_into(pos, &mut moves);
    moves
}

pub fn generate_pseudo_into(pos: &Position, moves: &mut Vec<Move>) {
    let us = pos.side_to_move();
    let them = us.opposite();
    let own = pos.occupancy(us);
    let enemy = pos.occupancy(them);
    let combined = pos.combined();

    // Pawns.
    let pawns = pos.piece_bb(us, PieceType::Pawn);
    for from in squares(pawns) {
        pawn_moves(pos, us, enemy, combined, from, moves);
    }

    // Knights.
    for from in squares(pos.piece_bb(us, PieceType::Knight)) {
        let targets = knight_attacks_of(from) & !own;
        push_from_to(pos, from, targets, enemy, moves);
    }

    // Sliding pieces.
    for from in squares(pos.piece_bb(us, PieceType::Bishop)) {
        push_from_to(
            pos,
            from,
            bishop_attacks(from, combined) & !own,
            enemy,
            moves,
        );
    }
    for from in squares(pos.piece_bb(us, PieceType::Rook)) {
        push_from_to(pos, from, rook_attacks(from, combined) & !own, enemy, moves);
    }
    for from in squares(pos.piece_bb(us, PieceType::Queen)) {
        push_from_to(
            pos,
            from,
            queen_attacks(from, combined) & !own,
            enemy,
            moves,
        );
    }

    // King (non-castling).
    for from in squares(pos.piece_bb(us, PieceType::King)) {
        let targets = king_attacks_of(from) & !own;
        push_from_to(pos, from, targets, enemy, moves);
    }

    castling_moves(pos, us, moves);
}

fn push_from_to(
    pos: &Position,
    from: u8,
    targets: Bitboard,
    enemy: Bitboard,
    moves: &mut Vec<Move>,
) {
    for to in squares(targets) {
        let mut mv = Move::new(from, to);
        mv.capture = enemy & square_bb(to) != 0;
        let _ = pos;
        moves.push(mv);
    }
}

fn pawn_moves(
    pos: &Position,
    us: Color,
    enemy: Bitboard,
    combined: Bitboard,
    from: u8,
    moves: &mut Vec<Move>,
) {
    let dir = us.pawn_rank_dir();
    let file = file_of(from) as i32;
    let rank = rank_of(from) as i32;
    let promo_rank = us.promotion_rank() as i32;
    let start_rank = us.pawn_start_rank() as i32;

    // Single push.
    let one_rank = rank + dir;
    if (0..8).contains(&one_rank) {
        let one = (one_rank * 8 + file) as u8;
        if combined & square_bb(one) == 0 {
            if one_rank == promo_rank {
                push_promotions(from, one, false, moves);
            } else {
                moves.push(Move::new(from, one));
                // Double push from the start rank through an empty square.
                if rank == start_rank {
                    let two = ((rank + 2 * dir) * 8 + file) as u8;
                    if combined & square_bb(two) == 0 {
                        let mut mv = Move::new(from, two);
                        mv.double_push = true;
                        moves.push(mv);
                    }
                }
            }
        }
    }

    // Captures (including en passant).
    for df in [-1i32, 1] {
        let nf = file + df;
        let nr = rank + dir;
        if !(0..8).contains(&nf) || !(0..8).contains(&nr) {
            continue;
        }
        let to = (nr * 8 + nf) as u8;
        if enemy & square_bb(to) != 0 {
            if nr == promo_rank {
                push_promotions(from, to, true, moves);
            } else {
                let mut mv = Move::new(from, to);
                mv.capture = true;
                moves.push(mv);
            }
        } else if pos.en_passant_square() == Some(to) {
            let mut mv = Move::new(from, to);
            mv.capture = true;
            mv.en_passant = true;
            moves.push(mv);
        }
    }
}

fn push_promotions(from: u8, to: u8, capture: bool, moves: &mut Vec<Move>) {
    for promo in [
        PieceType::Queen,
        PieceType::Rook,
        PieceType::Bishop,
        PieceType::Knight,
    ] {
        moves.push(Move::promotion(from, to, promo, capture));
    }
}

fn castling_moves(pos: &Position, us: Color, moves: &mut Vec<Move>) {
    let rights = pos.castling_rights();
    let enemy = us.opposite();
    let combined = pos.combined();
    let (king_from, wk, wq, bk, bq, k_rook, q_rook): (u8, u8, u8, u8, u8, u8, u8) = match us {
        Color::White => (4, CASTLE_WK, CASTLE_WQ, 0, 0, 7, 0),
        Color::Black => (60, 0, 0, CASTLE_BK, CASTLE_BQ, 63, 56),
    };
    let _ = (wk, wq, bk, bq);
    if pos.king_square(us) != Some(king_from) {
        return;
    }
    let king_right = if us == Color::White {
        CASTLE_WK
    } else {
        CASTLE_BK
    };
    let queen_right = if us == Color::White {
        CASTLE_WQ
    } else {
        CASTLE_BQ
    };
    let base = king_from - 4; // a-file square of the home rank

    let attacked = |sq: u8| pos.is_square_attacked(sq, enemy);
    if attacked(king_from) {
        return;
    }

    // King side: f,g empty; rook on h; e,f,g not attacked.
    if rights & king_right != 0
        && pos.piece_at(k_rook) == Some(crate::pieces::Piece::new(us, PieceType::Rook))
    {
        let f = base + 5;
        let g = base + 6;
        if combined & (square_bb(f) | square_bb(g)) == 0 && !attacked(f) && !attacked(g) {
            let mut mv = Move::new(king_from, g);
            mv.castle = Some(CastleSide::KingSide);
            moves.push(mv);
        }
    }

    // Queen side: b,c,d empty; rook on a; e,d,c not attacked.
    if rights & queen_right != 0
        && pos.piece_at(q_rook) == Some(crate::pieces::Piece::new(us, PieceType::Rook))
    {
        let b = base + 1;
        let c = base + 2;
        let d = base + 3;
        if combined & (square_bb(b) | square_bb(c) | square_bb(d)) == 0
            && !attacked(d)
            && !attacked(c)
        {
            let mut mv = Move::new(king_from, c);
            mv.castle = Some(CastleSide::QueenSide);
            moves.push(mv);
        }
    }
}

/// All fully legal moves for the side to move.
pub fn generate_legal(pos: &Position) -> Vec<Move> {
    let mut pseudo = Vec::with_capacity(64);
    generate_pseudo_into(pos, &mut pseudo);
    let us = pos.side_to_move();
    pseudo.retain(|mv| !pos.make_move(mv).in_check(us));
    pseudo
}

/// Number of leaf nodes in the legal move tree at `depth` (perft).
/// `perft(pos, 0) == 1` by definition.
pub fn perft(pos: &Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = generate_legal(pos);
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0u64;
    for mv in &moves {
        nodes += perft(&pos.make_move(mv), depth - 1);
    }
    nodes
}
