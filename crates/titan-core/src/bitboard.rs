//! 64-bit bitboard helpers.
//!
//! Bit `s` of a bitboard corresponds to square `s` (`A1 = 0` ... `H8 = 63`).

pub type Bitboard = u64;

pub const EMPTY: Bitboard = 0;
pub const FULL: Bitboard = u64::MAX;

#[inline]
pub const fn square_bb(square: u8) -> Bitboard {
    1u64 << square
}

#[inline]
pub const fn file_of(square: u8) -> u8 {
    square % 8
}

#[inline]
pub const fn rank_of(square: u8) -> u8 {
    square / 8
}

#[inline]
pub const fn make_square(file: u8, rank: u8) -> u8 {
    rank * 8 + file
}

/// Precomputed file bitboards, `FILE_BB[file]`.
pub const FILE_BB: [Bitboard; 8] = build_file_bb();
/// Precomputed rank bitboards, `RANK_BB[rank]`.
pub const RANK_BB: [Bitboard; 8] = build_rank_bb();

const fn build_file_bb() -> [Bitboard; 8] {
    let mut out = [0u64; 8];
    let mut file = 0u8;
    while file < 8 {
        let mut rank = 0u8;
        while rank < 8 {
            out[file as usize] |= 1u64 << (rank * 8 + file);
            rank += 1;
        }
        file += 1;
    }
    out
}

const fn build_rank_bb() -> [Bitboard; 8] {
    let mut out = [0u64; 8];
    let mut rank = 0u8;
    while rank < 8 {
        out[rank as usize] = 0xFFu64 << (rank * 8);
        rank += 1;
    }
    out
}

/// Iterate over the set squares of `bb`, lowest square first.
#[inline]
pub fn squares(mut bb: Bitboard) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        if bb == 0 {
            None
        } else {
            let sq = bb.trailing_zeros() as u8;
            bb &= bb - 1;
            Some(sq)
        }
    })
}

pub fn popcount(bb: Bitboard) -> u32 {
    bb.count_ones()
}

/// Human-readable square name, e.g. `28 -> "e4"`. Caller guarantees `square < 64`.
pub fn square_name(square: u8) -> String {
    let mut s = String::with_capacity(2);
    s.push((b'a' + file_of(square)) as char);
    s.push((b'1' + rank_of(square)) as char);
    s
}

/// Parse a two-character square name (`"e4"`). Returns `None` for anything else.
pub fn parse_square_name(name: &str) -> Option<u8> {
    let bytes = name.as_bytes();
    if bytes.len() != 2 {
        return None;
    }
    let file = bytes[0].wrapping_sub(b'a');
    let rank = bytes[1].wrapping_sub(b'1');
    if file >= 8 || rank >= 8 {
        return None;
    }
    Some(make_square(file, rank))
}
