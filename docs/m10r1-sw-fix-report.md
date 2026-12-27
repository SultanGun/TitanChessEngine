# M10.R1 service-worker build failure — root cause & fix

## Root cause (confirmed)
`apps/extension/vite.config.ts` copied `src/background.ts` **verbatim**
to `dist/background.js` ("plain module, no bundling needed"). The file
contains TypeScript-only syntax (`interface PingMessage`,
`type RuntimeSender`, `as` casts), so Chrome's MV3 module service
worker failed to parse it: `Uncaught SyntaxError: Unexpected strict
mode reserved word` / registration status 15. The M9/M10 "SW
registered" evidence was a misread: Google Chrome branded builds
ignore `--load-extension` entirely (logged:
`--load-extension is not allowed in Google Chrome, ignoring`), and
the `background.js` target observed belonged to the built-in Gemini
extension — TITAN's SW never registered in those runs.

## Fix
The Vite plugin now **transpiles** `src/background.ts` with esbuild
(`format: esm`, target es2022) during `closeBundle`. No manual dist
patching; manifest/permissions/CSP/message validation/PING-PONG/
setPanelBehavior behaviour preserved exactly.

## Verification (executed)
- Clean rebuild: `pnpm --filter @titan/extension run build` → 0.
- Generated `dist/background.js` is plain JS (no `interface`/`type`/
  `as` casts/`export {}`); `node --check` → 0.
- Node vm smoke with a chrome stub: setPanelBehavior called with
  `{openPanelOnActionClick:true}`, listener registered, PING→PONG,
  unknown→ERROR. PASS.
- cargo fmt/clippy/test 101 pass; tsc/lint/vitest/builds green.

## Remaining manual check (not fabricated)
Real Chrome registration + side-panel open still requires a Chromium
build that honors `--load-extension` (branded Google Chrome ignores
the flag) or a human headed session following
docs/m10r1-headed-chrome-checklist.md. No tag created.
