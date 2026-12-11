//! TITAN internal text protocol (commands/responses). Not UCI; see
//! `docs/architecture.md` for the protocol roadmap.

pub mod commands;
pub mod responses;

pub use commands::{parse_line, Command, ProtocolError};
