# M2 search design

## Public API (`titan-search`)

- `SearchLimits { max_depth, max_nodes, max_time_ms, use_quiescence, ordering }`
  with `new()` (defaults: depth ≤ MAX_PLY-2, uncapped nodes/time, qsearch +
  ordering on) and `fixed_depth(d)`. `max_nodes = u64::MAX` means uncapped.
- `search(&Position, &SearchLimits) -> SearchResult`, convenience
  `search_depth(pos, d)` (fixed depth, ordering+qsearch on).
- `SearchResult { best_move: Option<Move>, score: i32, principal_variation: Vec<Move>, completed_depth: u32, termination, stats }`
  plus `mate_in_plies()` and `pv_uci()`.
- `SearchStats { nodes, qnodes, beta_cutoffs, elapsed }` with
  `total_nodes()`, `cutoff_ratio()` ∈ [0,1] (cutoffs / total nodes),
  `nodes_per_second()`.
- `TerminationReason::{DepthLimit, NodeLimit, TimeLimit, NoLegalMoves}`.
- `alphabeta::{MAX_PLY=128, SCORE_MATE=1_000_000, SCORE_INF=2_000_000}`.
- Legacy `greedy_best_move` preserved unchanged for `titan-wasm`.

## Score convention

Centipawns from the side-to-move's perspective at the node (matches
`titan_eval::evaluate`). Root `score` is therefore from the root mover's
perspective. Mate: side to move is mated at ply `p` → `-(SCORE_MATE - p)`,
so faster mates score higher and the PV of a mate-in-1 (1 ply) scores
`SCORE_MATE - 1`. Stalemate = 0.

## Algorithm

- **Negamax alpha-beta** (fail-soft), full window at the root; legal moves
  generated at every node so terminal scores are exact at any depth.
- **Quiescence**: at depth 0, resolve captures/promotions (incl. en
  passant) with alpha-beta. In check: no stand-pat, all legal evasions are
  searched; mate/stalemate from the legal-move list. Not in check: stand-pat
  allowed, but *only* after confirming at least one legal move exists
  (stalemate scores 0, never stand-pat). Bounded by MAX_PLY and the same
  node/time limits.
- **Iterative deepening**: depths 1, 2, 3, … Only a *completed* iteration
  updates the reported best move/score/PV. A limit-stopped iteration is
  discarded whole — its PV is never exposed.
- **PV tracking**: triangular table in the per-search `Searcher` context
  (no per-node allocation, no globals). Root PV head always equals
  `best_move`; every completed result's PV replays legally (tested).
- **Ordering** (`ordering = true`): MVV-LVA-style `score_move` (captures
  by victim/attacker value, promotions by value), plus previous iteration's
  PV move forced first at the root. `false` = raw generator order (benchmark
  baseline; root does not honour the previous PV either).
- **No transposition table in M2** (deliberate; see transposition.rs).

## Limits & termination semantics

- Depth: iterative deepening stops after `max_depth` *completed* iterations
  → `DepthLimit`, `completed_depth == max_depth`.
- Nodes: `nodes + qnodes` counted on every node visit; hitting `max_nodes`
  stops immediately (`NodeLimit`). With `max_nodes = 0` no iteration
  completes: `completed_depth = 0`, empty PV, score = static eval, best
  move = first legal move (ordered if enabled) — always legal.
- Time: deadline polled every 2048 nodes (`TimeLimit`); overshoot ≤ one
  check interval of work. Reported `elapsed` always covers the whole call.
- Terminal root: `best_move = None`, `termination = NoLegalMoves`,
  `completed_depth = 0`, score = `-SCORE_MATE` (mated) or `0` (stalemate).
- `stopped` unwinds every recursion level immediately; partial scores from
  a stopped iteration are discarded by the driver.

## Known limitations

- Material-only evaluation (no positional terms, books, NNUE — by design).
- Immutable `make_move` + full legal generation per node: correct but slow
  (~0.3–0.8M nps locally; see benchmark report). Make/unmake is future work.
- No draw rules (fifty-move/repetition) in search.
- No TT: repeated positions are re-searched; scores stay reproducible.
- Root uses a full window (no aspiration windows) in M2.
