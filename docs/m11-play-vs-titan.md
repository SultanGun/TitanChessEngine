# M11 Play vs TITAN

Separate `#play` mode (web + extension screen), reusing the M5 board,
history model, SAN list and the Rust/WASM worker — no TS chess logic.

Difficulty = verified search-limit profiles over TIP's real parameters
(depth/nodes/time; move time enforced by node/depth caps in browser
path and documented as such):
Beginner d1/2k nodes, Pro d3/60k, Master d5/800k, Grandmaster d7/uncapped
nodes. Display bands (~800–1000 … 2500+) are labeled estimated/
unverified everywhere; no measured Elo is claimed. No candidate-
sampling strength reduction (kept explainable: pure budget scaling).

State machine: setup → player_turn → engine_thinking → player_turn;
finished on mate/stalemate/resign; engine_error on failures. Bestmove
results are validated through `applyMoves` against the authoritative
position before applying; gameId guards stale results across reset/
takeback; input is locked while the engine thinks. Takeback undoes a
full turn pair (engine reply + preceding human move), or the engine's
opening move when playing Black. Draw rules beyond mate/stalemate
(repetition/fifty-move/insufficient material) are NOT claimed — core
has none (documented in KNOWN_LIMITATIONS).

Training (M5) remains purely manual — Play mode never leaks into it.
