//! Internal text protocol commands (pre-UCI; a UCI layer is M2+ work).
//!
//! Grammar (one command per line):
//! - `perft <depth>` — count leaf nodes from the current position
//! - `fen` — print the current position as FEN
//! - `moves` — list legal moves in UCI notation
//! - `eval` — print static evaluation (centipawns, White perspective)
//! - `quit` — end the session

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Perft { depth: u32 },
    Fen,
    Moves,
    Eval,
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    Empty,
    UnknownCommand { token: String },
    InvalidArgument { command: String, argument: String },
    UnexpectedArgument { command: String },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::Empty => write!(f, "empty command"),
            ProtocolError::UnknownCommand { token } => write!(f, "unknown command {token:?}"),
            ProtocolError::InvalidArgument { command, argument } => {
                write!(f, "invalid argument {argument:?} for {command}")
            }
            ProtocolError::UnexpectedArgument { command } => {
                write!(f, "{command} takes no arguments")
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

pub fn parse_line(line: &str) -> Result<Command, ProtocolError> {
    let mut parts = line.split_whitespace();
    let Some(head) = parts.next() else {
        return Err(ProtocolError::Empty);
    };
    match head {
        "perft" => {
            let arg = parts.next().ok_or_else(|| ProtocolError::InvalidArgument {
                command: head.to_string(),
                argument: String::new(),
            })?;
            if parts.next().is_some() {
                return Err(ProtocolError::InvalidArgument {
                    command: head.to_string(),
                    argument: arg.to_string(),
                });
            }
            let depth: u32 = arg.parse().map_err(|_| ProtocolError::InvalidArgument {
                command: head.to_string(),
                argument: arg.to_string(),
            })?;
            Ok(Command::Perft { depth })
        }
        "fen" | "moves" | "eval" | "quit" => {
            if parts.next().is_some() {
                return Err(ProtocolError::UnexpectedArgument {
                    command: head.to_string(),
                });
            }
            Ok(match head {
                "fen" => Command::Fen,
                "moves" => Command::Moves,
                "eval" => Command::Eval,
                _ => Command::Quit,
            })
        }
        other => Err(ProtocolError::UnknownCommand {
            token: other.to_string(),
        }),
    }
}
