//! UCI command parsing and response formatting (M3).
//!
//! Scope: the commands in `docs/m3-uci-design.md`. This module is pure
//! text/validation — it never touches board state or search. Position
//! application lives in `crates/titan-engine`.
//!
//! Conventions:
//! - Scores cross this boundary in UCI form (`cp` centipawns, `mate N`
//!   moves-to-mate, sign from the side-to-move's perspective). Internal
//!   mate encoding (`SCORE_MATE - ply`) is converted in
//!   [`score_to_uci`]; the sentinel values themselves never leak out.

use std::fmt;

use titan_core::{FenError, Move, Position, START_FEN};
use titan_search::{IterationInfo, SearchResult, MAX_PLY, SCORE_MATE};

/// `go` subcommand limits (pre-mapping to `SearchLimits`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GoParams {
    pub depth: Option<u32>,
    pub nodes: Option<u64>,
    pub movetime_ms: Option<u64>,
    pub infinite: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UciCommand {
    Uci,
    IsReady,
    Quit,
    Stop,
    Ucinewgame,
    DebugOn,
    DebugOff,
    PositionStartpos { moves: Vec<String> },
    PositionFen { fen: String, moves: Vec<String> },
    Go(GoParams),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UciError {
    Empty,
    UnknownCommand(String),
    MissingArgument(&'static str),
    InvalidInteger { token: String },
    InvalidPositionKind(String),
    InvalidFenFields { found: usize },
    InvalidMove { token: String },
    UnexpectedArgument { command: &'static str },
}

impl fmt::Display for UciError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UciError::Empty => write!(f, "empty command"),
            UciError::UnknownCommand(c) => write!(f, "unknown command {c:?}"),
            UciError::MissingArgument(what) => write!(f, "missing argument: {what}"),
            UciError::InvalidInteger { token } => write!(f, "invalid integer {token:?}"),
            UciError::InvalidPositionKind(k) => {
                write!(f, "position kind must be startpos or fen, got {k:?}")
            }
            UciError::InvalidFenFields { found } => {
                write!(f, "FEN needs 4..=6 fields before `moves`, got {found}")
            }
            UciError::InvalidMove { token } => write!(f, "malformed move {token:?}"),
            UciError::UnexpectedArgument { command } => {
                write!(f, "{command} takes no arguments")
            }
        }
    }
}

impl std::error::Error for UciError {}

/// Engine identity lines for `uci` (sans `uciok`, appended by the caller).
pub const ENGINE_ID_LINES: [&str; 2] = ["id name TITAN 0.1.0", "id author TITAN Contributors"];

pub fn parse_uci_line(line: &str) -> Result<UciCommand, UciError> {
    let mut tokens = line.split_whitespace();
    let Some(head) = tokens.next() else {
        return Err(UciError::Empty);
    };
    let rest: Vec<&str> = tokens.collect();
    match head {
        "uci" => no_args("uci", &rest).map(|()| UciCommand::Uci),
        "isready" => no_args("isready", &rest).map(|()| UciCommand::IsReady),
        "quit" => no_args("quit", &rest).map(|()| UciCommand::Quit),
        "stop" => no_args("stop", &rest).map(|()| UciCommand::Stop),
        "ucinewgame" => no_args("ucinewgame", &rest).map(|()| UciCommand::Ucinewgame),
        "debug" => match rest.first() {
            Some(&"on") if rest.len() == 1 => Ok(UciCommand::DebugOn),
            Some(&"off") if rest.len() == 1 => Ok(UciCommand::DebugOff),
            _ => Err(UciError::InvalidInteger {
                token: rest.join(" "),
            }),
        },
        "position" => parse_position(&rest),
        "go" => parse_go(&rest),
        other => Err(UciError::UnknownCommand(other.to_string())),
    }
}

fn no_args(command: &'static str, rest: &[&str]) -> Result<(), UciError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(UciError::UnexpectedArgument { command })
    }
}

fn parse_position(rest: &[&str]) -> Result<UciCommand, UciError> {
    let Some(kind) = rest.first() else {
        return Err(UciError::MissingArgument("startpos|fen"));
    };
    match *kind {
        "startpos" => {
            let moves = parse_moves_tail(&rest[1..])?;
            Ok(UciCommand::PositionStartpos { moves })
        }
        "fen" => {
            // FEN = next 4..=6 tokens up to `moves` or end of line.
            let mut fen_tokens: Vec<String> = Vec::new();
            let mut idx = 1usize;
            while idx < rest.len() && rest[idx] != "moves" {
                fen_tokens.push(rest[idx].to_string());
                idx += 1;
            }
            if !(4..=6).contains(&fen_tokens.len()) {
                return Err(UciError::InvalidFenFields {
                    found: fen_tokens.len(),
                });
            }
            let fen = fen_tokens.join(" ");
            let moves = if idx < rest.len() {
                let tail = &rest[idx + 1..];
                check_move_tokens(tail)?;
                tail.iter().map(|s| s.to_string()).collect()
            } else {
                Vec::new()
            };
            Ok(UciCommand::PositionFen { fen, moves })
        }
        other => Err(UciError::InvalidPositionKind(other.to_string())),
    }
}

fn parse_moves_tail(rest: &[&str]) -> Result<Vec<String>, UciError> {
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    if rest[0] != "moves" {
        return Err(UciError::UnexpectedArgument {
            command: "position",
        });
    }
    check_move_tokens(&rest[1..])?;
    Ok(rest[1..].iter().map(|s| s.to_string()).collect())
}

fn check_move_tokens(tokens: &[&str]) -> Result<(), UciError> {
    for tok in tokens {
        if Move::parse_uci(tok).is_none() {
            return Err(UciError::InvalidMove {
                token: (*tok).to_string(),
            });
        }
    }
    Ok(())
}

fn parse_go(rest: &[&str]) -> Result<UciCommand, UciError> {
    let mut params = GoParams::default();
    let mut i = 0usize;
    while i < rest.len() {
        match rest[i] {
            "depth" => {
                let v = next_int(rest, i + 1, "depth")?;
                params.depth = Some(v as u32);
                i += 2;
            }
            "nodes" => {
                let v = next_int(rest, i + 1, "nodes")?;
                params.nodes = Some(v);
                i += 2;
            }
            "movetime" => {
                let v = next_int(rest, i + 1, "movetime")?;
                params.movetime_ms = Some(v);
                i += 2;
            }
            "infinite" => {
                params.infinite = true;
                i += 1;
            }
            other => {
                return Err(UciError::UnknownCommand(format!("go {other}")));
            }
        }
    }
    Ok(UciCommand::Go(params))
}

fn next_int(rest: &[&str], idx: usize, what: &'static str) -> Result<u64, UciError> {
    let Some(tok) = rest.get(idx) else {
        return Err(UciError::MissingArgument(what));
    };
    tok.parse::<u64>().map_err(|_| UciError::InvalidInteger {
        token: (*tok).to_string(),
    })
}

/// Convert an internal score (side-to-move perspective) to UCI text:
/// `cp <n>` or `mate <n>` (n in moves, sign = side to move is mating).
pub fn score_to_uci(score: i32) -> String {
    let mag = score.unsigned_abs() as i32;
    if mag > SCORE_MATE - MAX_PLY as i32 {
        let plies = SCORE_MATE - mag;
        // UCI mate is in full moves: ceil(plies/2).
        let mate_moves = ((plies + 1) / 2).max(1);
        let signed = if score < 0 { -mate_moves } else { mate_moves };
        format!("mate {signed}")
    } else {
        format!("cp {score}")
    }
}

/// Format one `info` line from a completed-iteration snapshot.
pub fn format_info(info: &IterationInfo, elapsed_ms: u64) -> String {
    let nodes = info.nodes + info.qnodes;
    let nps = if elapsed_ms == 0 {
        0
    } else {
        nodes * 1000 / elapsed_ms.max(1)
    };
    let mut line = format!(
        "info depth {} score {} nodes {} nps {} time {}",
        info.depth,
        score_to_uci(info.score),
        nodes,
        nps,
        elapsed_ms
    );
    if !info.principal_variation.is_empty() {
        line.push_str(" pv");
        for mv in &info.principal_variation {
            line.push(' ');
            line.push_str(&mv.to_uci());
        }
    }
    line
}

/// Format the final `info` line from a completed search result
/// (`depth 0` when no iteration completed — UCI GUIs tolerate this and
/// TITAN never fabricates a deeper claim).
pub fn format_final_info(result: &SearchResult) -> String {
    let info = IterationInfo {
        depth: result.completed_depth,
        score: result.score,
        principal_variation: result.principal_variation.clone(),
        nodes: result.stats.nodes,
        qnodes: result.stats.qnodes,
        elapsed: result.stats.elapsed,
    };
    let ms = result.stats.elapsed.as_millis() as u64;
    // Reuse the same shape; final line uses result snapshot counters.
    let _ = &info;
    let nodes = result.stats.total_nodes();
    let nps = if ms == 0 { 0 } else { nodes * 1000 / ms.max(1) };
    format!(
        "info depth {} score {} nodes {} nps {} time {}",
        result.completed_depth,
        score_to_uci(result.score),
        nodes,
        nps,
        ms
    )
}

/// `bestmove <move>` (`bestmove (none)` when mated/stalemated).
pub fn format_bestmove(result: &SearchResult) -> String {
    match &result.best_move {
        Some(mv) => format!("bestmove {}", mv.to_uci()),
        None => "bestmove (none)".to_string(),
    }
}

/// Engine error surfaced on stderr (never mixed into stdout protocol).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError {
    Parse(UciError),
    Fen(FenError),
    IllegalMove { token: String },
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Parse(e) => write!(f, "protocol error: {e}"),
            EngineError::Fen(e) => write!(f, "invalid FEN: {e}"),
            EngineError::IllegalMove { token } => write!(f, "illegal move {token:?}"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<UciError> for EngineError {
    fn from(e: UciError) -> EngineError {
        EngineError::Parse(e)
    }
}

impl From<FenError> for EngineError {
    fn from(e: FenError) -> EngineError {
        EngineError::Fen(e)
    }
}

/// Map `go` params to search limits. `movetime` becomes a hard deadline
/// (plus a small grace handled by the 2048-node poll); `infinite` means
/// no depth/node/time caps (terminated by `stop`). Distinct limits combine
/// (depth AND nodes AND time all apply; first hit wins).
pub fn go_to_limits(params: &GoParams) -> titan_search::SearchLimits {
    let mut limits = titan_search::SearchLimits {
        tt_entries: 1 << 20,
        ..titan_search::SearchLimits::new()
    };
    if let Some(d) = params.depth {
        limits.max_depth = d;
    }
    if let Some(n) = params.nodes {
        limits.max_nodes = n;
    }
    if let Some(ms) = params.movetime_ms {
        limits.max_time_ms = Some(ms);
    }
    limits
}

/// Apply a UCI `position` command to `current`, returning the new position
/// or an error (caller's previous position must be kept on error).
pub fn apply_position(current: &Position, command: &UciCommand) -> Result<Position, EngineError> {
    match command {
        UciCommand::PositionStartpos { moves } => replay(Position::initial(), moves),
        UciCommand::PositionFen { fen, moves } => {
            let base = Position::from_fen(fen)?;
            replay(base, moves)
        }
        _ => {
            let _ = current;
            Err(EngineError::Parse(UciError::UnknownCommand(
                "position expected".to_string(),
            )))
        }
    }
}

fn replay(mut pos: Position, moves: &[String]) -> Result<Position, EngineError> {
    for token in moves {
        let Some(mv) = pos.find_move_uci(token) else {
            return Err(EngineError::IllegalMove {
                token: token.clone(),
            });
        };
        pos = pos.make_move(&mv);
    }
    Ok(pos)
}

/// Default position before any `position` command (startpos).
pub fn default_position() -> Position {
    Position::from_fen(START_FEN).expect("startpos FEN is valid")
}
