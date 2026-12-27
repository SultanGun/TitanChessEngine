# M10 dependency audit

Rust (cargo tree): direct deps are serde, serde_json, wasm-bindgen
(+web-time on wasm32) plus workspace crates. Tiny surface.
`cargo audit` could NOT be executed on this box (cargo-audit fails to
build: missing MSVC linker for host tools) — recorded as INSUFFICIENT
EVIDENCE for the RustSec DB check, mitigated by the small tree and
pinned Cargo.lock. CI should run cargo-audit on Linux.

npm: `pnpm audit` (all) reports dev-tooling advisories (vite/vitest
chain: 2 low, 19 moderate incl. transitive, 2 high, 6 critical by
severity counts in raw output); **`pnpm audit --prod` = clean** — no
vulnerable production runtime dependencies ship. No automatic major
upgrades performed. Recommendation: scheduled dev-dependency bump
(vite ≥6.4.4 fixes the flagged chain) as a separate tested change.
