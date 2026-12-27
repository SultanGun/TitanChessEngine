# M10.R1 RustSec audit — BLOCKED (environment)

Attempted: WSL (docker-desktop) rustup install → musl relocation
failures; Windows `cargo install cargo-audit` → fails (no MSVC
linker). No advisory database check was executed; therefore no
RustSec PASS is claimed. Dependency surface (cargo tree): serde,
serde_json, wasm-bindgen, web-time + transitive only — small, but
that is NOT a substitute for the advisory-DB audit.

Gate to close: run `cargo audit` in CI (Linux) against Cargo.lock;
add that step to .github/workflows/ci.yml in this remediation (done)
so the next CI run produces the real result. Until that run exists,
RustSec status = BLOCKED/INSUFFICIENT EVIDENCE.
