# M6 transposition table design

Direct-mapped table indexed by `zobrist_key & mask`, sized by
`SearchLimits.tt_entries` (power-of-two rounded; 0 = disabled, the
default for existing callers so pre-M6 test behaviour is byte-identical;
UCI `go` and WASM paths opt in with 1<<20).

Entry: full 64-bit key, depth, bound (Exact/Lower/Upper), ply-normalized
score, best move. Probe requires full-key equality; insufficient-depth
entries never cut off (only used for hash-move ordering). Replacement:
deeper entry wins (own or foreign); equal depth replaces.

Mate normalization: scores beyond `SCORE_MATE-1000` are stored as
`score + ply` (for the mating side) / `score - ply` (mated side) and
converted back at probe with the probing ply — roundtrip-tested.

Integration: probe at main-search nodes only (depth>0), before move
ordering; usable cutoffs return immediately (PV integrity: root PV is
built from completed iterations at the root; non-root TT cutoffs only
return scores, never fabricated PV lines). Hash move ordered first.
Stats: probes/hits/cutoffs/occupancy + eval_calls (counted in main and
quiescence evaluations).

Correctness evidence: TT on/off produce identical scores and best moves
on the equivalence suite (tt.rs), mate-in-1 stable across repetitions,
and node counts never increase in the A/B benchmark.
