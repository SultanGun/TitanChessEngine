//! TITAN search (M2): negamax alpha-beta with iterative deepening,
//! quiescence search, principal-variation tracking, move ordering and
//! node/time/depth limits. See `docs/m2-search-design.md`.
//!
//! No transposition table yet (deliberately deferred; see
//! `transposition.rs`). Scores are centipawns from the side-to-move's
//! perspective; mate is encoded around `alphabeta::SCORE_MATE`.

pub mod alphabeta;
pub mod ordering;
pub mod quiescence;
pub mod search;
pub mod time_manager;
pub mod transposition;

pub use alphabeta::{MAX_PLY, SCORE_INF, SCORE_MATE};
pub use search::{
    greedy_best_move, search, search_depth, search_with_hook, IterationInfo, SearchLimits,
    SearchResult, SearchStats, TerminationReason,
};
