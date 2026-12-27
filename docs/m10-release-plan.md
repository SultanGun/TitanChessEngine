# M10 release plan

1. Security audit (extension/Rust/file/deps) + threat model.
2. Perf profiling (native perft/search/TT medians; WASM init/search/
   cancel; PGN parse/replay; extension startup/storage).
3. Extension E2E in headed Chrome if available; else honest
   INSUFFICIENT EVIDENCE classification for panel-open steps.
4. UX/a11y audit; fix only genuine defects.
5. Release engineering: version 0.1.0 frozen, CHANGELOG, packaged
   extension zip + SHA-256, web dist archive, contents audit
   (no sourcemaps by default in prod builds — verify), install/
   uninstall docs, known limitations.
6. CI hardening: bindgen step, extension build, extension test,
   frozen lockfile.
7. Full regression M0–M9; tag v0.1.0 only if all gates pass.
