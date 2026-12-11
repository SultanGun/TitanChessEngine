//! TITAN WebAssembly surface.
//!
//! M0/M1 scope: a plain Rust API over `titan-core`/`titan-eval`/`titan-search`
//! that compiles to `wasm32-unknown-unknown` as a `cdylib`. No `wasm-bindgen`
//! dependency yet — the JS bindings, worker glue and `wasm-pack` flow are M2
//! work (see `docs/roadmap.md`). The functions below are the exact surface the
//! bindings will wrap.

use titan_core::{generate_legal, parse_fen, perft, FenError, Position};

/// Parse `fen` and count perft leaves at `depth`.
pub fn perft_for_fen(fen: &str, depth: u32) -> Result<u64, FenError> {
    let pos = parse_fen(fen)?;
    Ok(perft(&pos, depth))
}

/// Parse `fen` and return its legal moves in UCI notation.
pub fn legal_moves_uci(fen: &str) -> Result<Vec<String>, FenError> {
    let pos = parse_fen(fen)?;
    Ok(generate_legal(&pos).iter().map(|m| m.to_uci()).collect())
}

/// Parse `fen` and return the static evaluation (centipawns, White perspective).
pub fn evaluate_fen(fen: &str) -> Result<i32, FenError> {
    let pos: Position = parse_fen(fen)?;
    Ok(titan_eval::evaluate_white(&pos))
}

/// Parse `fen`, then apply the depth-1 greedy placeholder move (plumbing
/// exercise only — not engine search) and return the resulting FEN.
pub fn greedy_move_fen(fen: &str) -> Result<String, FenError> {
    let pos = parse_fen(fen)?;
    match titan_search::greedy_best_move(&pos) {
        Some(mv) => Ok(pos.make_move(&mv).to_fen()),
        None => Ok(pos.to_fen()),
    }
}
