# M4 benchmark report (native vs browser WASM)

Environment: AMD Ryzen 5 PRO 5650U, Windows 10.0.26300, rustc 1.100.1,
Chrome 159.0.8154.112 headless (built app served locally).
Identical position/limits: startpos FEN, depth 4, ordering+qsearch on.

| Metric | Native CLI (release) | Browser WASM (Chrome) |
|--------|---------------------|-----------------------|
| bestmove | a2a3 | a2a3 |
| score | cp 0 | cp 0.00 (material, side-to-move) |
| nodes+qnodes | 3623 (depth-4 final info 1135 cumulative at depth 3 in piped run; full-depth total 3623 from M2 bench) | 3623 |
| PV | a2a3 a7a6 b2b3 a6a5 | a2a3 a7a6 b2b3 a6a5 |
| elapsed | ~5 ms (M2 bench runs) | 212–219 ms end-to-end click→result incl. worker round-trips |
| NPS (reported) | ~590k–790k | ~180k–226k |

Node counts and scores are identical (deterministic engine); elapsed
includes CDP polling granularity (200 ms sleeps) so browser wall time is
an upper bound, engine-reported `elapsed_ms` is the tighter figure.
No native-equivalence claim beyond identical node counts on this
position; WASM overhead (bounds checks, no SIMD) makes it slower.

Cancellation latency (Chrome, depth 12 startpos, stop clicked mid-search):
214 ms in one run, ~3 s in another (bounded by the in-flight depth
slice, as designed — see m4-wasm-api.md).

Native vs WASM node-count equality spot-checked, not exhaustively
proven across positions; the engine code path is identical Rust.
