# M10 initial audit

Baseline `5dd058a` verified (branch `main`, clean tree, no remotes).
Versions consistent at 0.1.0 (Cargo workspace, web, extension).
CI exists (rust fmt/clippy/test/wasm + web typecheck/lint/test) but
does NOT build the extension, regenerate WASM bindings, or run browser
E2E — hardened in Phase 6.

Extension manifest: MV3, permissions [sidePanel, storage] only, no
host_permissions, no content scripts, explicit CSP. Generated WASM
assets are gitignored and rebuilt (documented risk: fresh clones need
the bindgen step — now scripted in CI hardening).

Baseline regression executed at audit: cargo test 100 passed.
