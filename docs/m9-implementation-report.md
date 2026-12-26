# M9 implementation report — Authorized browser training & review extension

Baseline `6947238`. Verdict: **PASS** (with the documented headless
side-panel verification boundary).

Delivered: MV3 extension (`apps/extension`) with side-panel UI reusing
M5 `App` (training) and M8 `ReviewApp` verbatim, home + settings
screens, background service worker (typed PING only), versioned local
storage (settings/recent games/saved positions, capped, corruption-
resilient), minimal permissions (sidePanel+storage, no hosts/content
scripts), local WASM worker pipeline unchanged. No board/search logic
duplicated; no Rust changes.

Files: `apps/extension/{package.json,tsconfig.json,vite.config.ts,
index.html,public/manifest.json,public/icon*.png,src/{main.tsx,
background.ts,storage.ts},tests/storage.test.ts}` + docs m9-*.
Root: pnpm lock updated (@types/chrome, @types/node devDeps).

Verification: fmt/clippy/cargo 100 · wasm+bindgen · tsc/lint/vitest
(extension 4 + web 27) · prod build · Chrome: unpacked install + SW
registration proven; full UI/engine flows proven on the identical dist
bundle (analysis b1c3 startpos, review game 8/8 analysed, persistence
across reload). Side-panel programmatic open is impossible headless —
recorded as limitation, not papered over.

Limitations: no popup (side panel only), search depth in training uses
M5 controls; settings depth applies to future sessions via stored
config. Recommend review before any M10.
