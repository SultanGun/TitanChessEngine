# M3 UCI design

## Architecture

```
apps/engine-cli (bin `titan`)   stdin thread → channel → main loop
        │ writes stdout only; diagnostics → stderr
crates/titan-engine             Engine { position, worker, stop_flag, events }
        │ spawns one worker thread per `go`; mpsc WorkerEvents
crates/titan-protocol::uci      pure parsing/formatting (no state)
crates/titan-search             + search_with_hook (callback + Arc<AtomicBool> stop,
                                 backward-compatible; `search()` unchanged)
```

Dependency direction: `core → eval → search → protocol → engine → cli`.
`titan-protocol` gained a `titan-search` dependency for `SearchLimits`/
score types in formatters — still one-directional. The legacy internal
protocol (`perft`/`fen`/`moves`/`eval`) is untouched.

Location decision: `apps/engine-cli` is a Rust binary crate sharing the
`apps/` tree with the pnpm `apps/web`; the two toolchains do not interact
(pnpm-workspace globs `apps/*` — CI's pnpm step must not choke on the Rust
crate dir; verified: `apps/engine-cli` has no `package.json`, pnpm ignores
dirs without one... except it requires a manifest per workspace glob —
see Known limitations).

## Supported commands

`uci`, `isready`, `quit`, `stop`, `ucinewgame`, `debug on|off`,
`position startpos [moves ...]`, `position fen <4-6 fields> [moves ...]`,
`go depth N`, `go nodes N`, `go movetime N`, `go infinite` (combinable;
first limit hit wins).
Unsupported (parsed error → stderr `info string`, engine keeps running):
`setoption`, clock commands (`wtime`/`btime`/`winc`/`binc`), `ponder`,
mate/searchmoves — all rejected with `UnknownCommand` on the `go` line or
as unknown top-level commands. Documented limitation, safe behaviour.

## Search lifecycle

- One worker thread per accepted `go`. Events: `Info(IterationInfo)` per
  **completed** iteration (→ `info depth … score cp|mate … nodes … nps …
  time … pv …`, UCI score convention: sign from side-to-move perspective;
  mate converted from internal `SCORE_MATE-ply` to moves, ceil), then
  exactly one `Done` → `bestmove <uci>` (or `bestmove (none)` terminal).
- `stop`: sets the cooperative `Arc<AtomicBool>`; worker notices at the
  next 2048-node poll and returns the last completed iteration (legal
  fallback move if none). CLI drains infos then prints one bestmove.
- `quit`/EOF during search: same drain-then-print contract, then exit.
- Second `go`: previous search stopped and its outcome discarded inside
  `Engine::start_search`; only the new search's bestmove is emitted.
- `position`/`ucinewgame`: stop running search first; on parse/apply
  error the previous valid position is preserved, error → stderr.

## Error handling

All malformed input (unknown command, bad integer, missing arg, short
FEN, malformed/illegal move, invalid FEN) → typed `UciError`/`EngineError`
→ one stderr line `info string …`; stdout stays protocol-only; no panics
(fuzz-lite covered by unit + integration malformed tests).

## Example session (actual release binary output)

```
> uci
id name TITAN 0.1.0
id author TITAN Contributors
uciok
> isready
readyok
> position startpos moves e2e4 e7e5
> go depth 3
info depth 1 score cp 0 nodes 60 nps 0 time 0 pv a2a3
info depth 2 score cp 0 nodes 360 nps 360000 time 1 pv a2a3 a7a6
bestmove a2a3
```
(Depth 3 was cut by the immediate `quit` in the piped demo; the emitted
bestmove is from the last completed iteration — exactly the contract.)

Mate position `6k1/5ppp/8/8/8/8/8/R6K w - - 0 1`, `go depth 2`:
`info depth 1 score mate 1 … pv a1a8` → `bestmove a1a8`.

## Known limitations

- No clock management (`wtime` etc. rejected), no `setoption`, no
  opening book, no draw offers, no multi-PV.
- `nps 0` on sub-millisecond iterations (integer ms clock) — cosmetic.
- `go infinite` relies entirely on `stop` poll latency (≤2048 nodes).
- One `Arc<AtomicBool>` allocation per search (freed on join) — no leaks.
