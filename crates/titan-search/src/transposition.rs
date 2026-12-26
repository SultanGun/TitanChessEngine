//! Transposition table (M6): fixed-size, direct-mapped by Zobrist key.
//!
//! Entry validity is by full 64-bit key equality (never trust index alone).
//! Mate scores are normalized on store/probe by ply so a mate found at one
//! ply stays correct when reached at another. Replacement: deeper entry
//! wins; equal depth replaces (freshest line). Stats live in `Searcher`.

use titan_core::{Move, Position};

use crate::alphabeta::{SCORE_INF, SCORE_MATE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy, Debug)]
pub struct TtEntry {
    pub key: u64,
    pub depth: i32,
    pub bound: Bound,
    /// Score normalized at store time (mate relative to `ply`).
    pub score: i32,
    pub best_move: Option<Move>,
}

/// Convert a ply-relative mate score to a ply-independent stored value.
pub fn to_tt_score(score: i32, ply: i32) -> i32 {
    if score > SCORE_MATE - 1000 {
        score + ply
    } else if score < -(SCORE_MATE - 1000) {
        score - ply
    } else {
        score
    }
}

/// Convert a stored score back to the probing node's ply.
pub fn from_tt_score(score: i32, ply: i32) -> i32 {
    if score > SCORE_MATE - 1000 {
        score - ply
    } else if score < -(SCORE_MATE - 1000) {
        score + ply
    } else {
        score
    }
}

pub struct TranspositionTable {
    entries: Vec<Option<TtEntry>>,
    mask: usize,
    filled: usize,
}

impl TranspositionTable {
    pub fn new(entries: usize) -> TranspositionTable {
        let n = entries.next_power_of_two().max(1 << 10);
        TranspositionTable {
            entries: vec![None; n],
            mask: n - 1,
            filled: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.filled == 0
    }

    /// Occupied fraction in [0, 1].
    pub fn occupancy(&self) -> f64 {
        if self.entries.is_empty() {
            0.0
        } else {
            self.filled as f64 / self.entries.len() as f64
        }
    }

    fn slot(&self, key: u64) -> usize {
        (key as usize) & self.mask
    }

    /// Probe: `Some(entry)` only if the full key matches.
    pub fn probe(&self, key: u64) -> Option<TtEntry> {
        match self.entries[self.slot(key)] {
            Some(e) if e.key == key => Some(e),
            _ => None,
        }
    }

    pub fn store(
        &mut self,
        key: u64,
        depth: i32,
        bound: Bound,
        score: i32,
        best_move: Option<Move>,
        ply: i32,
    ) {
        let idx = self.slot(key);
        if let Some(old) = self.entries[idx] {
            if old.key != key && depth < old.depth {
                return; // keep deeper foreign entry
            }
            if old.key == key && depth < old.depth {
                return; // keep deeper own entry
            }
            if old.key != key {
                self.filled += 1;
            }
        } else {
            self.filled += 1;
        }
        self.entries[idx] = Some(TtEntry {
            key,
            depth,
            bound,
            score: to_tt_score(score, ply),
            best_move,
        });
    }

    /// Probe with alpha-beta semantics for `pos` at `ply`:
    /// returns `Some(score)` iff the entry is usable as a cutoff.
    pub fn probe_cutoff(
        &self,
        pos: &Position,
        depth: i32,
        ply: i32,
        mut alpha: i32,
        beta: i32,
    ) -> Option<i32> {
        let e = self.probe(pos.zobrist_key())?;
        if e.depth < depth {
            return None;
        }
        let score = from_tt_score(e.score, ply);
        match e.bound {
            Bound::Exact => Some(score),
            Bound::Lower => {
                if score > alpha {
                    alpha = score;
                }
                if alpha >= beta {
                    Some(score)
                } else {
                    None
                }
            }
            Bound::Upper => {
                if score < beta {
                    let _ = beta;
                }
                if score <= alpha {
                    Some(score)
                } else {
                    None
                }
            }
        }
    }

    pub fn hash_move_for(&self, pos: &Position) -> Option<Move> {
        self.probe(pos.zobrist_key()).and_then(|e| e.best_move)
    }
}

pub const TT_SCORE_INF_GUARD: i32 = SCORE_INF;
