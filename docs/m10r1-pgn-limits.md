# M10.R1 PGN input limits

Authoritative limit: **5 MiB (5,242,880 bytes)**, enforced in
`titan-core::pgn::parse_pgn` before any parsing (`MAX_PGN_BYTES`).
Every entry point funnels through it: native parser, WASM
`parse_pgn_text`/`replay_pgn`, web textarea import, extension file
import — one limit everywhere, no silent truncation (typed
`InputTooLarge` error surfaces in the UI; previous game preserved).

Boundary tests (Rust): empty = 0 games OK; exactly-at-limit valid game
parses; one byte over → InputTooLarge; large malformed input rejected
by size before parsing. UTF-8: JS File.text() decodes before the Rust
call; invalid sequences become U+FFFD and then fail SAN validation
safely (never a panic path).
