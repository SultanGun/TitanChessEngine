//! TITAN search. M0/M1: module layout + a depth-1 greedy placeholder only.
//! Alpha-beta, quiescence, transposition table and iterative deepening are
//! M2 work (see `docs/roadmap.md`); do not mistake `greedy_best_move` for search.

pub mod alphabeta;
pub mod ordering;
pub mod quiescence;
pub mod search;
pub mod time_manager;
pub mod transposition;

pub use search::greedy_best_move;
