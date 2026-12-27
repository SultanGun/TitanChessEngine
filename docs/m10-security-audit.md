# M10 security audit

Extension: MV3; permissions sidePanel+storage only; zero host
permissions; zero content scripts; CSP `script-src 'self'`; no remote
code (all JS/WASM/WASM-assets local); SW validates message shape;
no secrets in assets; local-only storage. PASS.

Rust/WASM: `unsafe_code=forbid` workspace-wide; FEN/PGN parsers return
typed errors (no panics on malformed input — fuzz-lite via test
suites); search bounded by node/time/depth limits and cooperative
cancellation; integer ranges checked by construction (scores ≪ i32
bounds, node counters u64); TT full-key validation. PASS.

File handling: PGN import goes through the Rust parser with typed
offset diagnostics; illegal SAN stops replay; export writes only
generated text via Blob download (no path traversal surface).
Corrupted storage → normalize to defaults (tested). Large-input:
parser is linear-scan; no explicit size cap (recorded LOW residual —
a multi-GB file could OOM the tab; mitigated by file-picker user
action only). Recommend a size cap in a future hardening pass.

No critical/high unresolved issues in shipped code paths. This is not
a claim of absolute security.
