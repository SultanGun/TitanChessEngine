//! TITAN evaluation. M1 scope: material balance only (see `docs/evaluation-design.md`).

pub mod evaluation;
pub mod king_safety;
pub mod material;
pub mod mobility;
pub mod pawns;
pub mod positional;

pub use evaluation::{evaluate, evaluate_white};
