# M10 baseline verification

- `cargo test --workspace` → 100 passed at `5dd058a` (perft unchanged).
- Web vitest 27 passed (M8 state); extension tests 4 passed.
- Extension dist builds; manifest minimal-permission verified by read.
- Known pre-existing gaps carried into M10 scope: CI lacks extension
  build + bindgen step; pnpm audit shows dev-only vulnerabilities
  (prod audit clean); `cargo audit` tool could not be built on this
  Windows/no-MSVC-linker box (recorded, not hidden).
