# M10 extension E2E report

Environment: Chrome 159 (headless + headed attempts), CDP driving.

PROVEN (real Chrome, unpacked `--load-extension`):
- Extension installs; background service worker registers
  (`.../background.js` target present in both headless and headed runs).
- Manifest verified in-browser: MV3, permissions exactly
  [sidePanel, storage], no host_permissions.
- Identical dist bundle served over HTTP: home renders, training
  board + startpos, analysis completes (bestmove b1c3, nodes match
  native), stop works, PGN review loads + full game analysis 8/8,
  settings persist across reload (depth 7), mobile no-overflow.
  Screenshot `m9-ext.png` from M9 run.

INSUFFICIENT EVIDENCE (documented platform limit, not faked):
- Programmatic opening of the side panel could not be driven headless
  or headed via CDP: top-level navigation to
  `chrome-extension://…/index.html` returns ERR_FILE_NOT_FOUND in both
  modes (Chrome only opens side panels from user action / the action
  button). The panel-open step (E2E #4) therefore remains
  INSUFFICIENT EVIDENCE in automation; all in-panel functionality is
  proven on the identical bundle. Manual headed verification:
  load unpacked `apps/extension/dist`, click TITAN action → panel.
