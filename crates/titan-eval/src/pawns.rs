//! Pawn-structure terms: doubled, isolated, passed pawns.
//! All values are small centipawn adjustments, White-relative computed by
//! the caller sign-flipping per colour via mirrored ranks.

use titan_core::{bitboard::FILE_BB, Color, PieceType, Position};

pub const DOUBLED_PENALTY: i32 = -12;
pub const ISOLATED_PENALTY: i32 = -10;
/// Passed-pawn bonus by relative advancement rank (0 = own pawn rank for
/// White: rank index-1 .. 6 for rank 7).
pub const PASSED_BONUS: [i32; 6] = [5, 10, 20, 35, 60, 100];

/// Pawn-structure score for `color` from that colour's perspective.
pub fn pawn_structure(color: Color, pos: &Position) -> i32 {
    let pawns = pos.piece_bb(color, PieceType::Pawn);
    let enemy = pos.piece_bb(color.opposite(), PieceType::Pawn);
    let mut score = 0i32;

    // Doubled / isolated per file.
    let mut counts = [0i32; 8];
    for sq in titan_core::bitboard::squares(pawns) {
        counts[titan_core::bitboard::file_of(sq) as usize] += 1;
    }
    for f in 0..8usize {
        if counts[f] > 1 {
            score += DOUBLED_PENALTY * (counts[f] - 1);
        }
        if counts[f] == 1 {
            let neighbour = (f > 0 && counts[f - 1] > 0) || (f < 7 && counts[f + 1] > 0);
            if !neighbour {
                score += ISOLATED_PENALTY;
            }
        }
    }

    // Passed pawns: no enemy pawn ahead on same/adjacent files.
    for sq in titan_core::bitboard::squares(pawns) {
        let file = titan_core::bitboard::file_of(sq) as i32;
        let rank = titan_core::bitboard::rank_of(sq) as i32;
        let mut passed = true;
        for ef in (file - 1)..=(file + 1) {
            if !(0..8).contains(&ef) {
                continue;
            }
            let ahead = if color == Color::White {
                mask_ranks_above(rank) & enemy & FILE_BB[ef as usize]
            } else {
                mask_ranks_below(rank) & enemy & FILE_BB[ef as usize]
            };
            if ahead != 0 {
                passed = false;
                break;
            }
        }
        if passed {
            let rel = if color == Color::White {
                rank - 1
            } else {
                6 - rank
            };
            if (0..6).contains(&rel) {
                score += PASSED_BONUS[rel as usize];
            }
        }
    }
    score
}

fn mask_ranks_above(rank: i32) -> u64 {
    let mut m = 0u64;
    for r in (rank + 1)..8 {
        m |= titan_core::bitboard::RANK_BB[r as usize];
    }
    // Include the pawn's own rank's neighbours ahead diagonally is NOT
    // part of passed-pawn definition; ranks strictly above only.
    m
}

fn mask_ranks_below(rank: i32) -> u64 {
    let mut m = 0u64;
    for r in 0..rank {
        m |= titan_core::bitboard::RANK_BB[r as usize];
    }
    m
}
