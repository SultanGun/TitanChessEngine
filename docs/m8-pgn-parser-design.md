# M8 PGN parser design

`titan-core::pgn`: byte-offset tokenizer over tag pairs + movetext.
Supported: all tag pairs (order preserved), mainline SAN, `{comments}`
(attached to preceding move; leading comment slot normalized away),
`$NAG`, balanced nested variations (preserved raw, not replayed),
results, multi-game files, SetUp/FEN roots. Explicitly rejected with
typed `PgnError` (offset-carrying): unterminated tag/comment, unbalanced
variation, invalid tag/NAG, `--` null moves, `%` escape lines, missing
result. Parser is independent of React; WASM `parse_pgn_text` exposes it
as JSON.
