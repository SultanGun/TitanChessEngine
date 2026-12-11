//! FEN parsing, serialization and validation.
//!
//! Parsing is strict: malformed input yields a typed [`FenError`], never a
//! partially-built position. `validate` additionally rejects positions that
//! cannot arise from legal play (missing/duplicated kings, pawns on the back
//! ranks, adjacent kings, the side *not* to move being in check, castling
//! rights without the king/rook on their home squares, and an en-passant
//! square without the pawn that just double-pushed).

use std::fmt;

use crate::bitboard::{make_square, square_bb, square_name, Bitboard};
use crate::pieces::{Color, Piece, PieceType};
use crate::position::{Position, CASTLE_BK, CASTLE_BQ, CASTLE_WK, CASTLE_WQ};

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FenError {
    WrongFieldCount { found: usize },
    WrongRankCount { found: usize },
    WrongFileCount { rank: usize, found: usize },
    InvalidCharacter { ch: char },
    InvalidDigit { ch: char },
    InvalidSideToMove { field: String },
    InvalidCastling { field: String },
    InvalidEnPassant { field: String },
    InvalidHalfmove { field: String },
    InvalidFullmove { field: String },
    MissingKing { color: Color },
    MultipleKings { color: Color },
    PawnOnBackRank { square: u8 },
    AdjacentKings,
    OpponentInCheck,
    CastlingWithoutKingOrRook { right: char },
    EnPassantWithoutPawn { square: u8 },
    TooManyPieces { color: Color },
    TooManyPawns { color: Color },
}

impl fmt::Display for FenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FenError::WrongFieldCount { found } => {
                write!(f, "FEN must have 4 to 6 fields, found {found}")
            }
            FenError::WrongRankCount { found } => {
                write!(f, "piece placement must have 8 ranks, found {found}")
            }
            FenError::WrongFileCount { rank, found } => {
                write!(f, "rank {rank} must span 8 files, found {found}")
            }
            FenError::InvalidCharacter { ch } => write!(f, "invalid character {ch:?} in FEN"),
            FenError::InvalidDigit { ch } => write!(f, "invalid digit {ch:?} in FEN"),
            FenError::InvalidSideToMove { field } => {
                write!(f, "invalid side-to-move field {field:?}")
            }
            FenError::InvalidCastling { field } => write!(f, "invalid castling field {field:?}"),
            FenError::InvalidEnPassant { field } => write!(f, "invalid en-passant field {field:?}"),
            FenError::InvalidHalfmove { field } => write!(f, "invalid halfmove clock {field:?}"),
            FenError::InvalidFullmove { field } => write!(f, "invalid fullmove number {field:?}"),
            FenError::MissingKing { color } => write!(f, "missing king for {color:?}"),
            FenError::MultipleKings { color } => write!(f, "{color:?} has more than one king"),
            FenError::PawnOnBackRank { square } => {
                write!(f, "pawn on back rank at {}", square_name(*square))
            }
            FenError::AdjacentKings => write!(f, "kings are on adjacent squares"),
            FenError::OpponentInCheck => {
                write!(f, "side not to move is in check (unreachable position)")
            }
            FenError::CastlingWithoutKingOrRook { right } => {
                write!(
                    f,
                    "castling right {right} without king/rook on home squares"
                )
            }
            FenError::EnPassantWithoutPawn { square } => {
                write!(
                    f,
                    "en-passant square {} without the pawn that double-pushed",
                    square_name(*square)
                )
            }
            FenError::TooManyPieces { color } => write!(f, "{color:?} has more than 16 pieces"),
            FenError::TooManyPawns { color } => write!(f, "{color:?} has more than 8 pawns"),
        }
    }
}

impl std::error::Error for FenError {}

/// Parse a FEN string (4-field form accepted; halfmove/fullmove default to 0/1
/// when omitted). The resulting position is validated.
pub fn parse_fen(fen: &str) -> Result<Position, FenError> {
    let fields: Vec<&str> = fen.split_whitespace().collect();
    if fields.len() < 4 || fields.len() > 6 {
        return Err(FenError::WrongFieldCount {
            found: fields.len(),
        });
    }

    // Piece placement.
    let ranks: Vec<&str> = fields[0].split('/').collect();
    if ranks.len() != 8 {
        return Err(FenError::WrongRankCount { found: ranks.len() });
    }
    let mut piece_bb = [[0u64; 6]; 2];
    for (rank_idx, rank_str) in ranks.iter().enumerate() {
        let rank = (7 - rank_idx) as u8; // FEN lists rank 8 first.
        let mut file: u8 = 0;
        for ch in rank_str.chars() {
            match ch {
                '1'..='8' => {
                    let n = ch as u8 - b'0';
                    if n == 0 || n > 8 {
                        return Err(FenError::InvalidDigit { ch });
                    }
                    file = file.saturating_add(n);
                }
                '0' | '9' => return Err(FenError::InvalidDigit { ch }),
                _ => {
                    let Some(kind) = PieceType::from_fen_char(ch) else {
                        return Err(FenError::InvalidCharacter { ch });
                    };
                    if file >= 8 {
                        return Err(FenError::WrongFileCount {
                            rank: rank_idx,
                            found: file as usize,
                        });
                    }
                    let color = if ch.is_ascii_uppercase() {
                        Color::White
                    } else {
                        Color::Black
                    };
                    let sq = make_square(file, rank);
                    piece_bb[color.index()][kind.index()] |= square_bb(sq);
                    file += 1;
                }
            }
        }
        if file != 8 {
            return Err(FenError::WrongFileCount {
                rank: rank_idx,
                found: file as usize,
            });
        }
    }

    // Side to move.
    let side = match fields[1] {
        "w" => Color::White,
        "b" => Color::Black,
        other => {
            return Err(FenError::InvalidSideToMove {
                field: other.to_string(),
            })
        }
    };

    // Castling.
    let castling = parse_castling(fields[2])?;

    // En passant.
    let ep_square = if fields[3] == "-" {
        None
    } else {
        match crate::bitboard::parse_square_name(fields[3]) {
            Some(sq) => Some(sq),
            None => {
                return Err(FenError::InvalidEnPassant {
                    field: fields[3].to_string(),
                })
            }
        }
    };

    // Clocks (optional fields 5 and 6).
    let halfmove: u32 = if fields.len() >= 5 {
        fields[4].parse().map_err(|_| FenError::InvalidHalfmove {
            field: fields[4].to_string(),
        })?
    } else {
        0
    };
    let fullmove: u32 = if fields.len() >= 6 {
        fields[5].parse().map_err(|_| FenError::InvalidFullmove {
            field: fields[5].to_string(),
        })?
    } else {
        1
    };
    if fullmove == 0 {
        return Err(FenError::InvalidFullmove {
            field: fields[5].to_string(),
        });
    }

    let pos = Position::from_parts(piece_bb, side, castling, ep_square, halfmove, fullmove);
    validate(&pos)?;
    Ok(pos)
}

fn parse_castling(field: &str) -> Result<u8, FenError> {
    if field == "-" {
        return Ok(0);
    }
    let mut rights = 0u8;
    let mut seen = [false; 4];
    for ch in field.chars() {
        let (bit, slot) = match ch {
            'K' => (CASTLE_WK, 0),
            'Q' => (CASTLE_WQ, 1),
            'k' => (CASTLE_BK, 2),
            'q' => (CASTLE_BQ, 3),
            _ => {
                return Err(FenError::InvalidCastling {
                    field: field.to_string(),
                })
            }
        };
        if seen[slot] {
            return Err(FenError::InvalidCastling {
                field: field.to_string(),
            });
        }
        seen[slot] = true;
        rights |= bit;
    }
    if rights == 0 {
        return Err(FenError::InvalidCastling {
            field: field.to_string(),
        });
    }
    Ok(rights)
}

/// Serialize `pos` to canonical FEN (always 6 fields, `-` for empty
/// castling/en-passant).
pub fn to_fen(pos: &Position) -> String {
    let mut out = String::new();
    for rank in (0..8u8).rev() {
        let mut empty = 0u8;
        for file in 0..8u8 {
            let sq = make_square(file, rank);
            match pos.piece_at(sq) {
                Some(piece) => {
                    if empty > 0 {
                        out.push((b'0' + empty) as char);
                        empty = 0;
                    }
                    let mut c = piece.kind.fen_char();
                    if piece.color == Color::Black {
                        c = c.to_ascii_lowercase();
                    }
                    out.push(c);
                }
                None => empty += 1,
            }
        }
        if empty > 0 {
            out.push((b'0' + empty) as char);
        }
        if rank > 0 {
            out.push('/');
        }
    }
    out.push(' ');
    out.push(if pos.side_to_move() == Color::White {
        'w'
    } else {
        'b'
    });
    out.push(' ');
    let rights = pos.castling_rights();
    if rights == 0 {
        out.push('-');
    } else {
        if rights & CASTLE_WK != 0 {
            out.push('K');
        }
        if rights & CASTLE_WQ != 0 {
            out.push('Q');
        }
        if rights & CASTLE_BK != 0 {
            out.push('k');
        }
        if rights & CASTLE_BQ != 0 {
            out.push('q');
        }
    }
    out.push(' ');
    match pos.en_passant_square() {
        Some(sq) => out.push_str(&square_name(sq)),
        None => out.push('-'),
    }
    out.push_str(&format!(
        " {} {}",
        pos.halfmove_clock(),
        pos.fullmove_number()
    ));
    out
}

/// Validate that `pos` could arise in legal play (see module docs).
pub fn validate(pos: &Position) -> Result<(), FenError> {
    for color in [Color::White, Color::Black] {
        let kings = pos.piece_bb(color, PieceType::King).count_ones();
        if kings == 0 {
            return Err(FenError::MissingKing { color });
        }
        if kings > 1 {
            return Err(FenError::MultipleKings { color });
        }
        let pawns = pos.piece_bb(color, PieceType::Pawn).count_ones();
        if pawns > 8 {
            return Err(FenError::TooManyPawns { color });
        }
        let total: u32 = PieceType::ALL
            .iter()
            .map(|&k| pos.piece_bb(color, k).count_ones())
            .sum();
        if total > 16 {
            return Err(FenError::TooManyPieces { color });
        }
        // No pawns on ranks 1 and 8.
        let back = crate::bitboard::RANK_BB[0] | crate::bitboard::RANK_BB[7];
        let bad = pos.piece_bb(color, PieceType::Pawn) & back;
        if bad != 0 {
            return Err(FenError::PawnOnBackRank {
                square: bad.trailing_zeros() as u8,
            });
        }
    }

    // Kings may not be adjacent.
    if let (Some(wk), Some(bk)) = (pos.king_square(Color::White), pos.king_square(Color::Black)) {
        let wf = crate::bitboard::file_of(wk) as i32;
        let wr = crate::bitboard::rank_of(wk) as i32;
        let bf = crate::bitboard::file_of(bk) as i32;
        let br = crate::bitboard::rank_of(bk) as i32;
        if (wf - bf).abs() <= 1 && (wr - br).abs() <= 1 {
            return Err(FenError::AdjacentKings);
        }
    }

    // The side not to move must not be in check.
    let not_to_move = pos.side_to_move().opposite();
    if pos.in_check(not_to_move) {
        return Err(FenError::OpponentInCheck);
    }

    // Castling rights require king and rook on their home squares.
    let rights = pos.castling_rights();
    let has =
        |color: Color, kind: PieceType, sq: u8| pos.piece_at(sq) == Some(Piece::new(color, kind));
    if rights & CASTLE_WK != 0
        && !(has(Color::White, PieceType::King, 4) && has(Color::White, PieceType::Rook, 7))
    {
        return Err(FenError::CastlingWithoutKingOrRook { right: 'K' });
    }
    if rights & CASTLE_WQ != 0
        && !(has(Color::White, PieceType::King, 4) && has(Color::White, PieceType::Rook, 0))
    {
        return Err(FenError::CastlingWithoutKingOrRook { right: 'Q' });
    }
    if rights & CASTLE_BK != 0
        && !(has(Color::Black, PieceType::King, 60) && has(Color::Black, PieceType::Rook, 63))
    {
        return Err(FenError::CastlingWithoutKingOrRook { right: 'k' });
    }
    if rights & CASTLE_BQ != 0
        && !(has(Color::Black, PieceType::King, 60) && has(Color::Black, PieceType::Rook, 56))
    {
        return Err(FenError::CastlingWithoutKingOrRook { right: 'q' });
    }

    // En passant: correct rank for the side to move, and the pawn that just
    // double-pushed sits directly behind the target square.
    if let Some(ep) = pos.en_passant_square() {
        let rank = crate::bitboard::rank_of(ep);
        let expected_rank = match pos.side_to_move() {
            Color::White => 5, // rank 6
            Color::Black => 2, // rank 3
        };
        if rank != expected_rank {
            return Err(FenError::InvalidEnPassant {
                field: square_name(ep),
            });
        }
        let pawn_sq = if pos.side_to_move() == Color::White {
            ep - 8
        } else {
            ep + 8
        };
        let pawn_color = pos.side_to_move().opposite();
        if pos.piece_at(pawn_sq) != Some(Piece::new(pawn_color, PieceType::Pawn)) {
            return Err(FenError::EnPassantWithoutPawn { square: ep });
        }
    }

    Ok(())
}

impl Position {
    /// The standard starting position.
    pub fn initial() -> Position {
        parse_fen(START_FEN).expect("startpos FEN is valid")
    }

    /// Parse `fen` (see [`parse_fen`]).
    pub fn from_fen(fen: &str) -> Result<Position, FenError> {
        parse_fen(fen)
    }

    /// Serialize to canonical FEN (see [`to_fen`]).
    pub fn to_fen(&self) -> String {
        to_fen(self)
    }
}

// Keep `Bitboard` referenced for documentation of the internal arrays.
#[allow(dead_code)]
type _PieceBbTable = [[Bitboard; 6]; 2];
