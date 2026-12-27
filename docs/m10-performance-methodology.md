# M10 performance methodology

Hardware: AMD Ryzen 5 PRO 5650U (12 logical), Windows 10.0.26300,
Chrome 159.0.8154.112, rustc 1.100.1 gnu, release opt-3/thin-LTO.
Native: tt_bench/search_bench examples (3 repetitions, medians in
harness) + one-off perft timing probe. WASM/browser: CDP-driven real
Chrome runs (startup, init, analysis latency, cancel latency, PGN
parse+replay wall time incl. polling granularity — upper bounds).
Node counts are deterministic; times are indicative single-machine
medians with run-to-run variance reported where observed. No Elo or
strength claims anywhere.
