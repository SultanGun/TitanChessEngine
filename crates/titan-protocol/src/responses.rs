//! Response formatting for the internal text protocol.

use titan_core::{Move, Position};

pub fn fen_response(pos: &Position) -> String {
    format!("fen {}", pos.to_fen())
}

pub fn perft_response(depth: u32, nodes: u64) -> String {
    format!("perft {depth} = {nodes}")
}

pub fn moves_response(moves: &[Move]) -> String {
    let mut s = String::from("moves");
    for mv in moves {
        s.push(' ');
        s.push_str(&mv.to_uci());
    }
    s
}

pub fn eval_response(centipawns_white: i32) -> String {
    format!("eval {centipawns_white}")
}

pub fn error_response(message: &str) -> String {
    format!("error {message}")
}
