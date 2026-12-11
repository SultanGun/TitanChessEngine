# Phase 0 report — Repository foundation (M0)

## Environment audit (run before any changes)

| Tool | Found |
|------|-------|
| Node.js | v26.13.0 |
| npm | 11.20.0 |
| git | 2.54.0.windows.1 |
| Rust / Cargo / rustup | **not installed** → installed stable (rustc/cargo 1.100.1) |
| pnpm | **not installed** → installed pnpm 9.15.0 locally |
| wasm-pack / wasm-bindgen | **not installed** (bindings deferred to M2; `wasm32-unknown-unknown` target built directly with cargo) |
| Target directory | did not exist; C: had only ~3.2 GB free, so the project lives at `D:\titan-chess-engine\` and the Rust toolchain under `D:\titan-dev\` (D: had ~158 GB free) |
| MSVC linker | Visual Studio shell present but no VC tools (`link.exe` missing) → local builds use the `stable-x86_64-pc-windows-gnu` toolchain via a per-directory `rustup override` (not committed); CI uses Linux/stables |

## Delivered

- Cargo workspace: `titan-core`, `titan-search`, `titan-eval`,
  `titan-protocol`, `titan-wasm` (dependency direction documented in
  `docs/architecture.md`).
- pnpm workspace: `apps/web` (Vite + React + strict TS), `packages/chess-types`,
  `packages/engine-client`, `packages/ui-components`.
- Config: `rustfmt.toml`, workspace Clippy (`all = warn`, gated with
  `-D warnings` in CI; pedantic deliberately off), TS `strict` +
  `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes`, ESLint flat
  config, Vitest, `.gitignore`, `LICENSE` (MIT).
- CI (`.github/workflows/ci.yml`): fmt check, Clippy `-D warnings`,
  `cargo test --workspace`, WASM build; pnpm install, typecheck, lint, web tests.
- Directory skeleton for components/workers/hooks/stores/services/styles,
  top-level `tests/` and `benchmarks/` (placeholders with READMEs).

## Verification (actually executed)

- `cargo fmt --all --check` → pass
- `cargo clippy --workspace --all-targets -- -D warnings` → pass (0 warnings)
- `cargo build -p titan-wasm --target wasm32-unknown-unknown` → pass
  (`titan_wasm.wasm`, ~2.3 MB debug)
- `pnpm install` (local node-linker override needed on this Windows box due
  to symlink EPERM; CI uses defaults), `pnpm run typecheck` → pass,
  `eslint --max-warnings=0` → pass, `vitest run` → 2 passed

## Known limitations

- `wasm-bindgen`/worker glue not wired (M2 by design); `titan-wasm` is a
  plain `cdylib` Rust surface.
- Local Windows builds need the GNU toolchain override (missing MSVC tools);
  this is machine-local and documented above, not part of the repo.
