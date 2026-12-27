# Release

Version: 0.1.0 (all packages aligned).

Artifacts (dist-release/, generated locally, not committed):
- titan-extension-0.1.0.zip — unpacked-extension folder contents
- titan-web-0.1.0.zip — static web build

Checksums (SHA-256, M11.1 fresh packages):
- titan-extension-0.1.0.zip 793CF3EF330688429A83772AB454A332789BEECA5585B451152B195E0D3CA551
- titan-web-0.1.0.zip 0F8446397A58913D2AA6C956FA64248EE72CFA0BB15E943FA8A6864C1E179730

Architecture: Rust core/search/eval → WASM worker → React web app
(manual training, sandbox, PGN review, Play vs TITAN) + MV3 side-panel
extension reusing the same components. Extension permissions:
sidePanel + storage only; CSP allows local WASM compilation via
'wasm-unsafe-eval' (no bare 'unsafe-eval'), no host permissions, no
content scripts, no network.

Features: interactive board with authoritative legal moves/SAN,
undo/redo/branching, FEN import/export, engine analysis with
material+PST evaluation (side-to-move cp, mate-aware), PV preview,
eval graph, PGN import/replay/classification/export (5 MiB cap),
Play vs TITAN with budget-scaled difficulty (Elo bands estimated/
unverified), local-only persistence.

Known limitations: see docs/KNOWN_LIMITATIONS.md (unverified Elo,
no repetition/fifty-move/insufficient-material draw rules, cancel
latency ≤ one depth slice, variations preserved not replayed).

Verification (M11.1): full regression green (cargo 101, vitest
30+4, browser E2E M5/M7/M8/M11 PASS, npm audits clean). Outstanding:
RustSec CI run + headed side-panel manual checklist
(docs/m10r1-headed-chrome-checklist.md). NOT tagged until those pass.
No store publication is performed by this repository process.
