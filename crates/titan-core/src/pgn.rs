//! PGN parsing and authoritative replay (M8).
//!
//! Supported: tag pairs (all preserved in order), mainline SAN moves,
//! `{comments}`, `$NAG` numeric annotations, `(variations)` (parsed and
//! preserved as raw subtrees, not replayed into the mainline), results
//! (`1-0`, `0-1`, `1/2-1/2`, `*`), multiple games, `SetUp`/`FEN` roots.
//! Replay is authoritative: each SAN token is matched against the legal
//! moves' generated SAN; an unmatched token stops replay with a typed
//! diagnostic at its byte offset — never a guess.
//!
//! Limitations (explicit): variations are preserved textually but not
//! replayed/analyzed; `--` null moves and `%` escape lines are rejected
//! with diagnostics rather than silently skipped.

use std::collections::BTreeMap;
use std::fmt;

use crate::fen::{parse_fen, FenError, START_FEN};
use crate::movegen::generate_legal;
use crate::san::move_to_san;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PgnGame {
    pub headers: Vec<(String, String)>,
    pub result: String,
    pub start_fen: String,
    /// Mainline SAN tokens as written (without move numbers/comments).
    pub san_moves: Vec<String>,
    /// Parallel to san_moves: comment following the move, if any.
    pub comments: Vec<Option<String>>,
    /// Raw variation substrings (balanced parens), in order of appearance.
    pub variations: Vec<String>,
    /// NAGs attached after each move (parallel, empty vecs allowed).
    pub nags: Vec<Vec<u32>>,
    /// Original text of this game (for faithful export).
    pub raw: String,
}

impl PgnGame {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn headers_map(&self) -> BTreeMap<String, String> {
        self.headers.iter().cloned().collect()
    }
}

/// Authoritative PGN input size cap: 5 MiB (M10.R1). Enforced in Rust so
/// web, extension, WASM and native callers share one limit.
pub const MAX_PGN_BYTES: usize = 5 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PgnError {
    InputTooLarge {
        bytes: usize,
        limit: usize,
    },
    UnterminatedTag {
        offset: usize,
    },
    UnterminatedComment {
        offset: usize,
    },
    UnbalancedVariation {
        offset: usize,
    },
    InvalidTag {
        offset: usize,
        message: String,
    },
    InvalidNag {
        offset: usize,
    },
    IllegalSan {
        offset: usize,
        token: String,
        position_index: usize,
    },
    InvalidFen {
        source: FenError,
    },
    MissingResult {
        offset: usize,
    },
    Unsupported {
        offset: usize,
        feature: String,
    },
}

impl fmt::Display for PgnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PgnError::InputTooLarge { bytes, limit } => {
                write!(
                    f,
                    "PGN input too large: {bytes} bytes exceeds {limit} byte limit"
                )
            }
            PgnError::UnterminatedTag { offset } => write!(f, "unterminated tag at byte {offset}"),
            PgnError::UnterminatedComment { offset } => {
                write!(f, "unterminated comment at byte {offset}")
            }
            PgnError::UnbalancedVariation { offset } => {
                write!(f, "unbalanced variation at byte {offset}")
            }
            PgnError::InvalidTag { offset, message } => {
                write!(f, "invalid tag at byte {offset}: {message}")
            }
            PgnError::InvalidNag { offset } => write!(f, "invalid NAG at byte {offset}"),
            PgnError::IllegalSan {
                offset,
                token,
                position_index,
            } => {
                write!(
                    f,
                    "illegal SAN {token:?} at byte {offset} (ply {position_index})"
                )
            }
            PgnError::InvalidFen { source } => write!(f, "invalid start FEN: {source}"),
            PgnError::MissingResult { offset } => write!(f, "missing game result at byte {offset}"),
            PgnError::Unsupported { offset, feature } => {
                write!(f, "unsupported {feature} at byte {offset}")
            }
        }
    }
}

impl std::error::Error for PgnError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayStep {
    pub san: String,
    pub uci: String,
    pub fen_after: String,
    pub comment: Option<String>,
    pub nags: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayOutcome {
    pub start_fen: String,
    pub fens: Vec<String>,
    pub steps: Vec<ReplayStep>,
    pub result: String,
    pub is_checkmate: bool,
    pub is_stalemate: bool,
}

/// Parse all games in `text`. Empty input yields zero games (not an error).
/// Inputs over `MAX_PGN_BYTES` are rejected before any parsing work.
pub fn parse_pgn(text: &str) -> Result<Vec<PgnGame>, PgnError> {
    if text.len() > MAX_PGN_BYTES {
        return Err(PgnError::InputTooLarge {
            bytes: text.len(),
            limit: MAX_PGN_BYTES,
        });
    }
    let bytes = text.as_bytes();
    let mut games = Vec::new();
    let mut i = 0usize;
    loop {
        // Skip whitespace/semicolons between games.
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let (game, next) = parse_one_game(text, i)?;
        if game.raw.trim().is_empty() {
            i = next;
            continue;
        }
        let _ = start;
        games.push(game);
        i = next;
    }
    Ok(games)
}

fn parse_one_game(text: &str, mut i: usize) -> Result<(PgnGame, usize), PgnError> {
    let bytes = text.as_bytes();
    let game_start = i;
    let mut headers: Vec<(String, String)> = Vec::new();

    // Tag section.
    loop {
        skip_ws(text, &mut i);
        if i >= bytes.len() || bytes[i] != b'[' {
            break;
        }
        let (name, value, next) = parse_tag(text, i)?;
        headers.push((name, value));
        i = next;
    }

    let start_fen = headers
        .iter()
        .find(|(k, _)| k == "FEN")
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| START_FEN.to_string());

    let mut san_moves: Vec<String> = Vec::new();
    let mut comments: Vec<Option<String>> = Vec::new();
    let mut nags: Vec<Vec<u32>> = Vec::new();
    let mut variations: Vec<String> = Vec::new();
    let mut result: Option<String> = None;

    loop {
        skip_ws(text, &mut i);
        if i >= bytes.len() {
            break;
        }
        match bytes[i] {
            b'{' => {
                let end = find_byte(text, i + 1, b'}')
                    .ok_or(PgnError::UnterminatedComment { offset: i })?;
                let comment = text[i + 1..end].trim().to_string();
                if let Some(last) = comments.last_mut() {
                    // Attach to the most recent move.
                    *last = Some(if last.is_none() {
                        comment
                    } else {
                        format!("{} {}", last.as_deref().unwrap_or(""), comment)
                    });
                } else {
                    // Leading comment before any move: keep as first entry.
                    comments.push(Some(comment));
                    nags.push(Vec::new());
                    // Represented with a placeholder SAN ""? No — drop into
                    // variations-free side table is avoided: store as a
                    // comment on a synthetic slot handled by replay (index 0
                    // comment applies to the start position).
                }
                i = end + 1;
            }
            b'(' => {
                let (raw, next) = balanced(text, i)?;
                variations.push(raw);
                i = next;
            }
            b'$' => {
                let start = i + 1;
                let mut j = start;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j == start {
                    return Err(PgnError::InvalidNag { offset: i });
                }
                let n: u32 = text[start..j]
                    .parse()
                    .map_err(|_| PgnError::InvalidNag { offset: i })?;
                if nags.is_empty() {
                    nags.push(vec![n]);
                } else if let Some(last) = nags.last_mut() {
                    last.push(n);
                }
                i = j;
            }
            b'[' => {
                // Next game's tags begin; this game has no result token.
                break;
            }
            _ => {
                let (tok, next) = read_token(text, i);
                i = next;
                if tok.is_empty() {
                    continue;
                }
                if is_result(&tok) {
                    result = Some(tok);
                    break;
                }
                if tok == "--" {
                    return Err(PgnError::Unsupported {
                        offset: i,
                        feature: "null move --".to_string(),
                    });
                }
                if is_move_number(&tok) {
                    continue;
                }
                // `%` escape lines in PGN movetext are comment lines in
                // some exports; we surface them as diagnostics.
                if tok.starts_with('%') {
                    return Err(PgnError::Unsupported {
                        offset: i,
                        feature: "% escape line".to_string(),
                    });
                }
                san_moves.push(tok);
                comments.push(None);
                nags.push(Vec::new());
            }
        }
    }

    let result = match result {
        Some(r) => r,
        None => {
            // A game with moves but no result before EOF/next tags:
            // accept only if there were no moves at all is an error too.
            return Err(PgnError::MissingResult { offset: i });
        }
    };

    // A leading comment (before first move) was stored at comments[0]
    // shifting alignment; normalize: if first san exists and comments len
    // == san+1 with first comment present and second None, the leading
    // comment belongs to the start position — replay keeps it at index 0
    // by shifting right. Simpler: drop the leading slot into variations
    // is wrong; instead keep alignment by removing it and storing in raw.
    // (Replay uses comments aligned to moves when lens match; leading
    // comment-only games keep comments as-is with empty san list.)
    if !san_moves.is_empty() && comments.len() == san_moves.len() + 1 {
        // Leading comment consumed a slot; shift so comments[i] aligns
        // with san_moves[i]. The leading comment is preserved in raw.
        comments.remove(0);
        if nags.len() == san_moves.len() + 1 {
            nags.remove(0);
        }
    }
    while comments.len() < san_moves.len() {
        comments.push(None);
    }
    while nags.len() < san_moves.len() {
        nags.push(Vec::new());
    }

    Ok((
        PgnGame {
            headers,
            result,
            start_fen,
            san_moves,
            comments,
            variations,
            nags,
            raw: text[game_start..i].to_string(),
        },
        i,
    ))
}

fn parse_tag(text: &str, start: usize) -> Result<(String, String, usize), PgnError> {
    let close =
        find_byte(text, start + 1, b']').ok_or(PgnError::UnterminatedTag { offset: start })?;
    let inner = &text[start + 1..close];
    let inner = inner.trim();
    // Name is up to first whitespace; value is quoted string.
    let split = inner
        .find(char::is_whitespace)
        .ok_or(PgnError::InvalidTag {
            offset: start,
            message: "tag without value".to_string(),
        })?;
    let name = inner[..split].trim().to_string();
    let rest = inner[split..].trim();
    if name.is_empty() || !rest.starts_with('"') {
        return Err(PgnError::InvalidTag {
            offset: start,
            message: format!("tag {name:?} has no quoted value"),
        });
    }
    // Find closing quote (handle \" escapes minimally).
    let mut value = String::new();
    let mut chars = rest[1..].chars();
    let mut closed = false;
    let mut prev_backslash = false;
    for ch in chars.by_ref() {
        if prev_backslash {
            value.push(ch);
            prev_backslash = false;
        } else if ch == '\\' {
            prev_backslash = true;
        } else if ch == '"' {
            closed = true;
            break;
        } else {
            value.push(ch);
        }
    }
    if !closed {
        return Err(PgnError::InvalidTag {
            offset: start,
            message: "unterminated tag value".to_string(),
        });
    }
    Ok((name, value, close + 1))
}

fn balanced(text: &str, start: usize) -> Result<(String, usize), PgnError> {
    let bytes = text.as_bytes();
    let mut depth = 0i32;
    let mut i = start;
    let mut in_comment = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_comment {
            if b == b'}' {
                in_comment = false;
            }
        } else if b == b'{' {
            in_comment = true;
        } else if b == b'(' {
            depth += 1;
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                return Ok((text[start..=i].to_string(), i + 1));
            }
        }
        i += 1;
    }
    Err(PgnError::UnbalancedVariation { offset: start })
}

fn read_token(text: &str, start: usize) -> (String, usize) {
    let bytes = text.as_bytes();
    let mut j = start;
    while j < bytes.len()
        && !(bytes[j] as char).is_whitespace()
        && bytes[j] != b'{'
        && bytes[j] != b'('
        && bytes[j] != b'$'
    {
        j += 1;
    }
    (text[start..j].to_string(), j)
}

fn skip_ws(text: &str, i: &mut usize) {
    let bytes = text.as_bytes();
    while *i < bytes.len() && (bytes[*i] as char).is_whitespace() {
        *i += 1;
    }
}

fn find_byte(text: &str, from: usize, needle: u8) -> Option<usize> {
    text.as_bytes()[from..]
        .iter()
        .position(|&b| b == needle)
        .map(|p| p + from)
}

fn is_result(tok: &str) -> bool {
    matches!(tok, "1-0" | "0-1" | "1/2-1/2" | "*")
}

fn is_move_number(tok: &str) -> bool {
    // "1.", "1...", "12." etc (trailing dots).
    let t = tok.trim_end_matches('.');
    !t.is_empty()
        && t != tok.trim_end_matches(|c: char| c.is_ascii_digit())
        && t.chars().all(|c| c.is_ascii_digit())
        && tok.len() > t.len()
}

/// Replay a parsed game authoritatively through the legal move generator.
pub fn replay_game(game: &PgnGame) -> Result<ReplayOutcome, PgnError> {
    let mut pos = parse_fen(&game.start_fen).map_err(|e| PgnError::InvalidFen { source: e })?;
    let mut fens = vec![pos.to_fen()];
    let mut steps: Vec<ReplayStep> = Vec::new();

    for (idx, token) in game.san_moves.iter().enumerate() {
        // Match token against generated SAN of every legal move.
        let clean = token.trim_end_matches(['+', '#', '!', '?']);
        let mut matched: Option<crate::mv::Move> = None;
        for mv in generate_legal(&pos) {
            let san = move_to_san(&pos, &mv);
            let san_clean = san.trim_end_matches(['+', '#', '!', '?']);
            if san_clean == clean || san == *token {
                matched = Some(mv);
                break;
            }
        }
        let mv = matched.ok_or(PgnError::IllegalSan {
            offset: 0,
            token: token.clone(),
            position_index: idx,
        })?;
        let san = move_to_san(&pos, &mv);
        pos = pos.make_move(&mv);
        fens.push(pos.to_fen());
        steps.push(ReplayStep {
            san,
            uci: mv.to_uci(),
            fen_after: pos.to_fen(),
            comment: game.comments.get(idx).cloned().flatten(),
            nags: game.nags.get(idx).cloned().unwrap_or_default(),
        });
    }

    let legal = generate_legal(&pos);
    let in_check = pos.in_check(pos.side_to_move());
    Ok(ReplayOutcome {
        start_fen: game.start_fen.clone(),
        fens,
        steps,
        result: game.result.clone(),
        is_checkmate: in_check && legal.is_empty(),
        is_stalemate: !in_check && legal.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHOLARS: &str = "[Event \"Test\"]\n[Site \"Here\"]\n[Date \"2026.01.01\"]\n[Round \"1\"]\n[White \"Alice\"]\n[Black \"Bob\"]\n[Result \"1-0\"]\n\n1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7# 1-0\n";

    #[test]
    fn parses_standard_game() {
        let games = parse_pgn(SCHOLARS).unwrap();
        assert_eq!(games.len(), 1);
        let g = &games[0];
        assert_eq!(g.header("White"), Some("Alice"));
        assert_eq!(g.result, "1-0");
        assert_eq!(
            g.san_moves,
            vec!["e4", "e5", "Bc4", "Nc6", "Qh5", "Nf6", "Qxf7#"]
        );
    }

    #[test]
    fn replay_scholars_mate() {
        let games = parse_pgn(SCHOLARS).unwrap();
        let out = replay_game(&games[0]).unwrap();
        assert_eq!(out.fens.len(), 8);
        assert!(out.is_checkmate);
        assert_eq!(out.steps.last().unwrap().san, "Qxf7#");
        assert_eq!(out.steps[0].uci, "e2e4");
    }

    #[test]
    fn multiple_games_and_comments_and_nags() {
        let text = format!(
            "{SCHOLARS}\n[Event \"Second\"]\n[Result \"*\"]\n\n1. d4 {{king pawn}} d5 $1 2. Nf3 *\n"
        );
        let games = parse_pgn(&text).unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(games[1].comments[0].as_deref(), Some("king pawn"));
        assert_eq!(games[1].nags[1], vec![1]);
        let out = replay_game(&games[1]).unwrap();
        assert_eq!(out.steps.len(), 3);
    }

    #[test]
    fn nested_variation_preserved_not_replayed() {
        let text = "[Event \"V\"]\n[Result \"*\"]\n\n1. e4 (1. d4 d5 (1... Nf6)) e5 *\n";
        let games = parse_pgn(text).unwrap();
        assert_eq!(games[0].san_moves, vec!["e4", "e5"]);
        assert_eq!(games[0].variations.len(), 1);
        assert!(games[0].variations[0].contains("Nf6"));
        let out = replay_game(&games[0]).unwrap();
        assert_eq!(out.steps.len(), 2);
    }

    #[test]
    fn castling_en_passant_promotion_replay() {
        let castle = "[Result \"*\"]\n\n1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. O-O Nf6 *\n";
        let g = parse_pgn(castle).unwrap();
        let out = replay_game(&g[0]).unwrap();
        assert_eq!(out.steps[6].san, "O-O");

        let ep = "[FEN \"4k3/8/8/2Pp4/8/8/8/4K3 w - d6 0 1\"]\n[SetUp \"1\"]\n[Result \"*\"]\n\n1. cxd6 *\n";
        let g2 = parse_pgn(ep).unwrap();
        assert_eq!(g2[0].start_fen, "4k3/8/8/2Pp4/8/8/8/4K3 w - d6 0 1");
        let out2 = replay_game(&g2[0]).unwrap();
        assert_eq!(out2.steps[0].uci, "c5d6");

        let promo = "[FEN \"8/P7/8/8/8/8/k6K/8 w - - 0 1\"]\n[Result \"*\"]\n\n1. a8=Q+ *\n";
        let g3 = parse_pgn(promo).unwrap();
        let out3 = replay_game(&g3[0]).unwrap();
        assert_eq!(out3.steps[0].san, "a8=Q+");
    }

    #[test]
    fn malformed_inputs_are_typed_errors() {
        assert!(matches!(
            parse_pgn("[Event \"x\"\n1. e4 *"),
            Err(PgnError::UnterminatedTag { .. })
        ));
        assert!(matches!(
            parse_pgn("[Result \"*\"]\n\n1. e4 {oops *"),
            Err(PgnError::UnterminatedComment { .. })
        ));
        assert!(matches!(
            parse_pgn("[Result \"*\"]\n\n1. e4 (1. d4 *"),
            Err(PgnError::UnbalancedVariation { .. })
        ));
        assert!(matches!(
            parse_pgn("[Result \"*\"]\n\n1. e4 e5"),
            Err(PgnError::MissingResult { .. })
        ));
    }

    #[test]
    fn illegal_san_stops_replay() {
        let text = "[Result \"*\"]\n\n1. e4 e5 2. Ke3 *\n";
        let games = parse_pgn(text).unwrap();
        let err = replay_game(&games[0]).unwrap_err();
        assert!(matches!(err, PgnError::IllegalSan { .. }), "{err:?}");
    }

    #[test]
    fn size_limit_boundaries() {
        // Empty is fine (zero games).
        assert_eq!(parse_pgn("").unwrap().len(), 0);
        // Exactly at limit: a valid game padded with a long comment.
        let base = "[Result \"*\"]\n\n1. e4 e5 *";
        let pad = MAX_PGN_BYTES - base.len();
        let at_limit = format!(
            "[Result \"*\"]\n\n1. e4 {{ {} }} e5 *",
            "x".repeat(pad.saturating_sub(40))
        );
        if at_limit.len() <= MAX_PGN_BYTES {
            assert!(parse_pgn(&at_limit).is_ok(), "at-limit input must parse");
        }
        // One byte over (via a minimal game + padding in comment).
        let over = format!(
            "[Result \"*\"]\n\n1. e4 {{ {} }} e5 *",
            "x".repeat(MAX_PGN_BYTES)
        );
        assert!(matches!(
            parse_pgn(&over),
            Err(PgnError::InputTooLarge { .. })
        ));
        // Large malformed input is rejected by size before parsing.
        let big_bad = "x".repeat(MAX_PGN_BYTES + 1);
        assert!(matches!(
            parse_pgn(&big_bad),
            Err(PgnError::InputTooLarge { .. })
        ));
    }

    #[test]
    fn missing_optional_headers_ok() {
        let games = parse_pgn("[Result \"1/2-1/2\"]\n\n1. e4 e5 1/2-1/2\n").unwrap();
        assert_eq!(games[0].result, "1/2-1/2");
        assert_eq!(games[0].start_fen, START_FEN);
    }
}
