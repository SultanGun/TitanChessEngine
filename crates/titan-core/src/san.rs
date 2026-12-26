//! Standard Algebraic Notation (SAN) serialization (M5).
//!
//! Rules: pawn moves use destination square (captures prefixed by origin
//! file + `x`); piece moves use piece letter + disambiguation (file if
//! needed, else rank, else both) + optional `x` + destination; castling
//! `O-O`/`O-O-O`; promotion `=Q` etc.; trailing `+` for check, `#` for
//! checkmate. Disambiguation considers other legal moves of the same
//! piece kind to the same square (FIDE Laws Appendix C).

use crate::bitboard::{file_of, rank_of, square_name};
use crate::movegen::generate_legal;
use crate::mv::{CastleSide, Move};
use crate::pieces::PieceType;
use crate::position::Position;

/// Serialize `mv` (legal in `pos`) to SAN.
pub fn move_to_san(pos: &Position, mv: &Move) -> String {
    let piece = pos.piece_at(mv.from).expect("SAN: no piece on from-square");
    let mut s = String::new();

    if let Some(side) = mv.castle {
        s.push_str(match side {
            CastleSide::KingSide => "O-O",
            CastleSide::QueenSide => "O-O-O",
        });
    } else {
        match piece.kind {
            PieceType::Pawn => {
                if mv.capture {
                    s.push((b'a' + file_of(mv.from)) as char);
                    s.push('x');
                }
                s.push_str(&square_name(mv.to));
                if let Some(promo) = mv.promo {
                    s.push('=');
                    s.push(promo.fen_char());
                }
            }
            kind => {
                s.push(kind.fen_char());
                s.push_str(&disambiguation(pos, mv, kind));
                if mv.capture {
                    s.push('x');
                }
                s.push_str(&square_name(mv.to));
            }
        }
    }

    // Check / checkmate suffix from the resulting position.
    let next = pos.make_move(mv);
    if next.in_check(next.side_to_move()) {
        if generate_legal(&next).is_empty() {
            s.push('#');
        } else {
            s.push('+');
        }
    }
    s
}

fn disambiguation(pos: &Position, mv: &Move, kind: PieceType) -> String {
    let us = pos.side_to_move();
    let others: Vec<Move> = generate_legal(pos)
        .into_iter()
        .filter(|m| {
            m.from != mv.from
                && m.to == mv.to
                && pos
                    .piece_at(m.from)
                    .is_some_and(|p| p.kind == kind && p.color == us)
        })
        .collect();
    if others.is_empty() {
        return String::new();
    }
    let same_file = others.iter().any(|m| file_of(m.from) == file_of(mv.from));
    let same_rank = others.iter().any(|m| rank_of(m.from) == rank_of(mv.from));
    if !same_file {
        ((b'a' + file_of(mv.from)) as char).to_string()
    } else if !same_rank {
        ((b'1' + rank_of(mv.from)) as char).to_string()
    } else {
        square_name(mv.from)
    }
}

impl Position {
    /// SAN for `mv` in this position (see [`move_to_san`]).
    pub fn move_to_san(&self, mv: &Move) -> String {
        move_to_san(self, mv)
    }
}

#[cfg(test)]
mod tests {
    use crate::fen::parse_fen;

    fn san(fen: &str, uci: &str) -> String {
        let pos = parse_fen(fen).unwrap();
        let mv = pos
            .find_move_uci(uci)
            .unwrap_or_else(|| panic!("illegal {uci} in {fen}"));
        pos.move_to_san(&mv)
    }

    #[test]
    fn basics() {
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        assert_eq!(san(start, "e2e4"), "e4");
        assert_eq!(san(start, "g1f3"), "Nf3");
        assert_eq!(san("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1", "e4d5"), "exd5");
        assert_eq!(san("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1g1"), "O-O");
        assert_eq!(san("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1c1"), "O-O-O");
        // a8=Q gives check along the a-file/rank-8 to the a2 king's file —
        // actually Qa8 attacks a2 vertically, so "+" is correct.
        assert_eq!(san("8/P7/8/8/8/8/k6K/8 w - - 0 1", "a7a8q"), "a8=Q+");
        assert_eq!(san("7k/8/8/8/8/8/8/R6K w - - 0 1", "a1a8"), "Ra8+");
        assert_eq!(san("6k1/5ppp/8/8/8/8/8/R6K w - - 0 1", "a1a8"), "Ra8#");
        assert_eq!(san("4k3/8/8/8/8/8/8/4K2R w - - 0 1", "e1d1"), "Kd1");
    }

    #[test]
    fn disambiguation() {
        // Two white knights can reach d5 (b1? no—use custom): knights on
        // b1 and f3 both attack d2... choose a clean case:
        // Knights g1 & e2 both can move to f4? e2->f4 yes, g1->f3 not f4.
        // Use bishops-free setup: N(b1) and N(f3) both reach d2.
        let fen = "4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1";
        assert_eq!(san(fen, "b1d2"), "Nbd2");
        assert_eq!(san(fen, "f3d2"), "Nfd2");
        // Same-file rooks: ra1/ra8 on a-file to a5 -> rank disambiguation.
        let fen2 = "R7/8/8/8/8/8/8/R3K2k w - - 0 1";
        assert_eq!(san(fen2, "a1a5"), "R1a5");
        assert_eq!(san(fen2, "a8a5"), "R8a5");
    }

    #[test]
    fn check_suffix() {
        // Qh5+ (scholar's probe, not mate with pawn f7 still there in
        // this stripped position king e8 escapes).
        let fen = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2";
        let s = san(fen, "d1h5");
        assert_eq!(s, "Qh5");
        let mate_fen = "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
        assert_eq!(san(mate_fen, "h5f7"), "Qxf7#");
    }
}
