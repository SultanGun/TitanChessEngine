# M10.R1 regression report (actually executed)

- cargo fmt --check 0 · clippy -D warnings 0 · cargo test 100+ passed
  (incl. new PGN size-limit boundary test; perft unchanged).
- WASM release build + bindgen 0; web/extension prod builds 0.
- tsc strict 0 · lint web+extension 0 · vitest web 27 + extension 4.
- `pnpm install --frozen-lockfile` succeeds (lockfile consistent).
- Chrome: M5 E2E PASS, M8 review E2E PASS (final bundles).
- pnpm audit: full clean; --prod clean.
- RustSec: BLOCKED in this environment (WSL musl-only, no MSVC
  linker); CI step added — pending first CI run.
- Headed side-panel manual verification: REQUIRED (checklist doc);
  not performed by agent.

No tests weakened or skipped; the one pre-existing node_modules
linkage corruption after install churn was repaired by reinstall
(hoisted), not by editing tests.
