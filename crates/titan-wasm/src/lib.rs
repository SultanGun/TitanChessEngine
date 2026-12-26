//! TITAN WebAssembly surface (M4): wasm-bindgen API for the browser
//! worker, plus the plain Rust fns from M0/M1 (kept, native-tested).
//!
//! Browser contract (see `docs/m4-wasm-api.md`):
//! - `init()` — must be called once after module instantiation.
//! - `validate_fen(fen)` → JSON `{ok:true,...}` / `{ok:false,error}`.
//! - `analyze(fen, max_depth, max_nodes)` → JSON result string
//!   (bestmove/score/pv/depth/nodes/nps) or a structured error JSON.
//! - `analyze_step(...)` — chunked per-depth execution used by the
//!   worker so cancellation is checked between depths.
//!
//! Scores are **material-only centipawns from the side-to-move's
//! perspective**, plus `mate_in_moves` when forced mate. No panics cross
//! the boundary: malformed input returns `{"ok":false,...}` JSON.

use serde::{Deserialize, Serialize};
use titan_core::pgn::{parse_pgn, replay_game};
use titan_core::{generate_legal, parse_fen, perft, FenError, Position};
use titan_search::{search, SearchLimits, SearchResult, SCORE_MATE};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn init() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
}

// ---------------------------------------------------------------------------
// Native (non-bindgen) surface kept from M0/M1 — used by native tests and
// as the implementation core of the bindings below.
// ---------------------------------------------------------------------------

pub fn perft_for_fen(fen: &str, depth: u32) -> Result<u64, FenError> {
    let pos = parse_fen(fen)?;
    Ok(perft(&pos, depth))
}

pub fn legal_moves_uci(fen: &str) -> Result<Vec<String>, FenError> {
    let pos = parse_fen(fen)?;
    Ok(generate_legal(&pos).iter().map(|m| m.to_uci()).collect())
}

pub fn evaluate_fen(fen: &str) -> Result<i32, FenError> {
    let pos: Position = parse_fen(fen)?;
    Ok(titan_eval::evaluate_white(&pos))
}

pub fn greedy_move_fen(fen: &str) -> Result<String, FenError> {
    let pos = parse_fen(fen)?;
    match titan_search::greedy_best_move(&pos) {
        Some(mv) => Ok(pos.make_move(&mv).to_fen()),
        None => Ok(pos.to_fen()),
    }
}

// ---------------------------------------------------------------------------
// Structured (de)serializable payloads.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Deserialize)]
pub struct AnalyzeRequest {
    pub fen: String,
    pub max_depth: u32,
    /// 0 = uncapped.
    pub max_nodes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnalyzeOutcome {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    /// Canonical FEN of the validated input position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_move: Option<String>,
    /// Centipawns, side-to-move perspective (material-only eval).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_cp: Option<i32>,
    /// Forced mate in N moves (UCI convention, signed), if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mate_in_moves: Option<i32>,
    pub completed_depth: u32,
    pub principal_variation: Vec<String>,
    pub nodes: u64,
    pub qnodes: u64,
    pub elapsed_ms: u64,
    pub nps: u64,
}

impl AnalyzeOutcome {
    fn error(message: String, kind: &str) -> AnalyzeOutcome {
        AnalyzeOutcome {
            ok: false,
            error: Some(message),
            error_kind: Some(kind.to_string()),
            fen: None,
            best_move: None,
            score_cp: None,
            mate_in_moves: None,
            completed_depth: 0,
            principal_variation: Vec::new(),
            nodes: 0,
            qnodes: 0,
            elapsed_ms: 0,
            nps: 0,
        }
    }

    fn from_result(fen: String, r: &SearchResult) -> AnalyzeOutcome {
        let ms = r.stats.elapsed.as_millis() as u64;
        let nps = if ms == 0 {
            0
        } else {
            r.stats.total_nodes() * 1000 / ms.max(1)
        };
        let (score_cp, mate) = split_score(r.score);
        AnalyzeOutcome {
            ok: true,
            error: None,
            error_kind: None,
            fen: Some(fen),
            best_move: r.best_move.map(|m| m.to_uci()),
            score_cp: Some(score_cp),
            mate_in_moves: mate,
            completed_depth: r.completed_depth,
            principal_variation: r.principal_variation.iter().map(|m| m.to_uci()).collect(),
            nodes: r.stats.nodes,
            qnodes: r.stats.qnodes,
            elapsed_ms: ms,
            nps,
        }
    }
}

/// Internal mate encoding → (centipawn score, optional UCI mate moves).
fn split_score(score: i32) -> (i32, Option<i32>) {
    let mag = score.unsigned_abs() as i32;
    if mag > SCORE_MATE - titan_search::MAX_PLY as i32 {
        let plies = SCORE_MATE - mag;
        let moves = ((plies + 1) / 2).max(1);
        (score, Some(if score < 0 { -moves } else { moves }))
    } else {
        (score, None)
    }
}

fn analyze_inner(req: &AnalyzeRequest) -> AnalyzeOutcome {
    if req.max_depth == 0 {
        return AnalyzeOutcome::error("max_depth must be >= 1".to_string(), "invalid_config");
    }
    let pos = match parse_fen(&req.fen) {
        Ok(p) => p,
        Err(e) => return AnalyzeOutcome::error(format!("{e}"), "invalid_fen"),
    };
    let limits = SearchLimits {
        max_depth: req.max_depth,
        max_nodes: if req.max_nodes == 0 {
            u64::MAX
        } else {
            req.max_nodes
        },
        ..SearchLimits::new()
    };
    let result = search(&pos, &limits);
    AnalyzeOutcome::from_result(pos.to_fen(), &result)
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApplyMovesRequest {
    pub fen: String,
    pub moves: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApplyMovesOutcome {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side_to_move: Option<String>,
    pub in_check: bool,
    pub is_checkmate: bool,
    pub is_stalemate: bool,
    pub legal_moves: Vec<String>,
    pub san_moves: Vec<String>,
    pub board: Vec<String>,
}

impl ApplyMovesOutcome {
    fn error(message: String, kind: &str) -> ApplyMovesOutcome {
        ApplyMovesOutcome {
            ok: false,
            error: Some(message),
            error_kind: Some(kind.to_string()),
            fen: None,
            side_to_move: None,
            in_check: false,
            is_checkmate: false,
            is_stalemate: false,
            legal_moves: Vec::new(),
            san_moves: Vec::new(),
            board: Vec::new(),
        }
    }
}

pub fn apply_moves_inner(req_json: &str) -> String {
    let req: ApplyMovesRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => {
            return serde_json::to_string(&ApplyMovesOutcome::error(
                format!("bad request: {e}"),
                "invalid_config",
            ))
            .unwrap_or_else(|_| err_json("serialize"));
        }
    };
    let mut pos = match parse_fen(&req.fen) {
        Ok(p) => p,
        Err(e) => {
            return serde_json::to_string(&AnalyzeOutcomeError::fen(e))
                .unwrap_or_else(|_| err_json("serialize"));
        }
    };
    let mut sans: Vec<String> = Vec::new();
    for token in &req.moves {
        let Some(mv) = pos.find_move_uci(token) else {
            return serde_json::to_string(&ApplyMovesOutcome::error(
                format!("illegal move {token:?}"),
                "illegal_move",
            ))
            .unwrap_or_else(|_| err_json("serialize"));
        };
        sans.push(pos.move_to_san(&mv));
        pos = pos.make_move(&mv);
    }
    let legal = generate_legal(&pos);
    let in_check = pos.in_check(pos.side_to_move());
    let mut board: Vec<String> = Vec::with_capacity(64);
    for sq in 0..64u8 {
        board.push(match pos.piece_at(sq) {
            Some(p) => {
                let c = p.kind.fen_char();
                if p.color == titan_core::Color::Black {
                    c.to_ascii_lowercase().to_string()
                } else {
                    c.to_string()
                }
            }
            None => String::new(),
        });
    }
    let outcome = ApplyMovesOutcome {
        ok: true,
        error: None,
        error_kind: None,
        fen: Some(pos.to_fen()),
        side_to_move: Some(match pos.side_to_move() {
            titan_core::Color::White => "white".to_string(),
            titan_core::Color::Black => "black".to_string(),
        }),
        in_check,
        is_checkmate: in_check && legal.is_empty(),
        is_stalemate: !in_check && legal.is_empty(),
        legal_moves: legal.iter().map(|m| m.to_uci()).collect(),
        san_moves: sans,
        board,
    };
    serde_json::to_string(&outcome).unwrap_or_else(|_| err_json("serialize"))
}

struct AnalyzeOutcomeError;
impl AnalyzeOutcomeError {
    fn fen(e: FenError) -> ApplyMovesOutcome {
        ApplyMovesOutcome::error(format!("{e}"), "invalid_fen")
    }
}

#[wasm_bindgen]
pub fn apply_moves(request_json: &str) -> String {
    apply_moves_inner(request_json)
}

/// Chunked step: run exactly `depth` (one iterative-deepening target).
/// The worker calls this once per depth so it can check CANCEL between
/// depths. Returns the same outcome shape; `completed_depth` tells the
/// worker how far it actually got (limits may cut it short).
fn analyze_step_inner(fen: &str, depth: u32, max_nodes: u64) -> AnalyzeOutcome {
    analyze_inner(&AnalyzeRequest {
        fen: fen.to_string(),
        max_depth: depth,
        max_nodes,
    })
}

// ---------------------------------------------------------------------------
// JS-facing bindings. All return JSON strings; errors are JSON payloads,
// never thrown panics (except truly impossible internal failures).
// ---------------------------------------------------------------------------

/// Parse PGN text into headers + mainline SAN (no replay).
#[wasm_bindgen]
pub fn parse_pgn_text(text: &str) -> String {
    match parse_pgn(text) {
        Ok(games) => {
            let payload: Vec<serde_json::Value> = games
                .iter()
                .map(|g| {
                    serde_json::json!({
                        "headers": g.headers_map(),
                        "result": g.result,
                        "startFen": g.start_fen,
                        "sanMoves": g.san_moves,
                        "comments": g.comments,
                        "nags": g.nags,
                        "variations": g.variations,
                        "raw": g.raw,
                    })
                })
                .collect();
            serde_json::json!({ "ok": true, "games": payload }).to_string()
        }
        Err(e) => serde_json::json!({
            "ok": false,
            "error": e.to_string(),
            "errorKind": "invalid_pgn",
        })
        .to_string(),
    }
}

/// Replay the first game in `text` authoritatively; returns per-ply FEN/SAN/UCI.
#[wasm_bindgen]
pub fn replay_pgn(text: &str) -> String {
    let games = match parse_pgn(text) {
        Ok(g) => g,
        Err(e) => {
            return serde_json::json!({ "ok": false, "error": e.to_string(), "errorKind": "invalid_pgn" })
                .to_string()
        }
    };
    let Some(game) = games.first() else {
        return serde_json::json!({ "ok": false, "error": "no game found", "errorKind": "invalid_pgn" })
            .to_string();
    };
    match replay_game(game) {
        Ok(out) => serde_json::json!({
            "ok": true,
            "headers": game.headers_map(),
            "result": out.result,
            "startFen": out.start_fen,
            "fens": out.fens,
            "steps": out.steps.iter().map(|s| serde_json::json!({
                "san": s.san, "uci": s.uci, "fenAfter": s.fen_after,
                "comment": s.comment, "nags": s.nags,
            })).collect::<Vec<_>>(),
            "isCheckmate": out.is_checkmate,
            "isStalemate": out.is_stalemate,
            "raw": game.raw,
            "variations": game.variations,
        })
        .to_string(),
        Err(e) => serde_json::json!({
            "ok": false,
            "error": e.to_string(),
            "errorKind": "illegal_move",
        })
        .to_string(),
    }
}

#[wasm_bindgen]
pub fn validate_fen(fen: &str) -> String {
    match parse_fen(fen) {
        Ok(pos) => {
            let legal = generate_legal(&pos).len();
            let outcome = AnalyzeOutcome {
                ok: true,
                error: None,
                error_kind: None,
                fen: Some(pos.to_fen()),
                best_move: None,
                score_cp: None,
                mate_in_moves: None,
                completed_depth: 0,
                principal_variation: Vec::new(),
                nodes: legal as u64,
                qnodes: 0,
                elapsed_ms: 0,
                nps: 0,
            };
            serde_json::to_string(&outcome).unwrap_or_else(|_| err_json("serialize"))
        }
        Err(e) => serde_json::to_string(&AnalyzeOutcome::error(format!("{e}"), "invalid_fen"))
            .unwrap_or_else(|_| err_json("serialize")),
    }
}

#[wasm_bindgen]
pub fn analyze(fen: &str, max_depth: u32, max_nodes: u64) -> String {
    let req = AnalyzeRequest {
        fen: fen.to_string(),
        max_depth,
        max_nodes,
    };
    match serde_json::to_string(&analyze_inner(&req)) {
        Ok(s) => s,
        Err(_) => err_json("serialize"),
    }
}

#[wasm_bindgen]
pub fn analyze_step(fen: &str, depth: u32, max_nodes: u64) -> String {
    match serde_json::to_string(&analyze_step_inner(fen, depth, max_nodes)) {
        Ok(s) => s,
        Err(_) => err_json("serialize"),
    }
}

fn err_json(kind: &str) -> String {
    serde_json::to_string(&AnalyzeOutcome::error(
        "internal serialization failure".to_string(),
        kind,
    ))
    .unwrap_or_else(|_| "{\"ok\":false,\"error_kind\":\"serialize\"}".to_string())
}

#[cfg(target_arch = "wasm32")]
mod console_error_panic_hook {
    pub fn set_once() {}
}
