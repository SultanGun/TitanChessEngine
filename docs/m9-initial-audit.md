# M9 initial audit

Baseline `6947238` verified, tree clean. Baseline: cargo test 100 passed.

Reuse map: M5 manual board (`App`), M8 review (`ReviewApp`), M7 sandbox
components, `WorkerEngineClient`, worker protocol, WASM bindings.
Extension reuses them via relative imports in a new `apps/extension`
Vite app (side-panel entry = same React tree). No Rust changes needed.
pnpm-workspace globs `apps/*` already cover the new app.
