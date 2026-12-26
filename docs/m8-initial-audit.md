# M8 initial audit

Baseline `78f937a` verified (branch `main`, clean tree). Baseline:
`cargo test --workspace` → 92 passed (perft unchanged).

Existing reusable pieces: SAN serializer (`titan-core::san`,
FIDE disambiguation), strict FEN (`parse_fen`), M5 history model
(rootFen/fens/moves/index invariants map 1:1 onto PGN replay), worker
analyze/applyMoves, M6 eval/TT. Missing: PGN tokenizer/parser, SAN→move
resolution against legal moves (matching by generated SAN string, the
authoritative approach — no TS legality), game analysis pipeline,
classification, review dashboard.

Decision: parser + replay in `titan-core::pgn` (deterministic, native
tests, WASM-callable); UI consumes replayed FEN/SAN arrays only.
