# M10 final regression report

Executed at M10 (final state):
- cargo fmt --check 0 · clippy -D warnings 0 · cargo test 100 passed
  (perft M0–M1, search/eval/TT M2/M6, UCI M3, SAN M5, PGN M8 suites).
- WASM release build + bindgen regen 0.
- tsc strict 0 · lint (web+extension) 0 · vitest web 27 + extension 4.
- Production builds: web 0, extension 0; extension package validated
  (manifest/permissions/assets present).
- Chrome: M5 E2E 20/20, M7 sandbox PASS, M8 review PASS (all on final
  or unchanged bundles); extension install+SW proven in real Chrome,
  side-panel programmatic open INSUFFICIENT EVIDENCE (platform limit).

Skips: none silently skipped. cargo-audit not executable on this box
(no MSVC linker) — recorded in dependency audit; CI (Linux) is the
place to add it.
