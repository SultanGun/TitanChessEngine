# M10.R1 initial audit

Baseline `b611c55` verified (branch `main`, clean tree, no remotes, no
tags). M10 reports reviewed: security (no critical/high in shipped
paths), dependencies (prod npm clean; dev advisories; cargo-audit not
executed), perf, extension E2E (panel-open insufficient evidence).
PGN entry points: Rust `parse_pgn`/`replay_game`, WASM
`parse_pgn_text`/`replay_pgn`, web/extension file+textarea import via
worker `REPLAY_PGN`. No size cap anywhere (M10 residual LOW).
