//! TITAN chess core (M1): bitboard board representation, FEN, attack
//! detection, fully legal move generation and perft.
//!
//! Conventions:
//! - Squares are `u8` `0..64`, `A1 = 0` ... `H8 = 63`
//!   (`file = sq % 8`, `rank = sq / 8`).
//! - No `unsafe` code anywhere in this crate (`unsafe_code = "forbid"` at
//!   workspace level).
//! - No global mutable state; attack tables are `const`.

pub mod attacks;
pub mod bitboard;
pub mod fen;
pub mod movegen;
pub mod mv;
pub mod pgn;
pub mod pieces;
pub mod position;
pub mod san;
pub mod zobrist;

pub use fen::{parse_fen, to_fen, FenError, START_FEN};
pub use movegen::{generate_legal, generate_pseudo, perft};
pub use mv::{CastleSide, Move};
pub use pgn::{parse_pgn, replay_game, PgnError, PgnGame, ReplayOutcome, ReplayStep};
pub use pieces::{Color, Piece, PieceType};
pub use position::Position;
pub use san::move_to_san;
