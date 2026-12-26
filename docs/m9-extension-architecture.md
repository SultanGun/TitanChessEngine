# M9 extension architecture

Manifest V3, side panel entry (`side_panel.default_path`), background
service worker (module) that only answers `PING`/`GET_SETTINGS` runtime
messages — no content scripts, no host permissions, no external
connections. The engine worker runs inside the extension page exactly
as in the web app (same Vite worker pipeline + WASM assets).

Screens: Home (mode picker + status), Training (M5 manual board),
PGN Review (M8 ReviewApp reused verbatim), Settings (depth/nodes/
orientation persisted locally). Analysis/Sandbox modes of the web app
remain available via the shared components; extension home links to
them by mounting the same components.

Permissions: `sidePanel`, `storage` only. CSP is the MV3 default
(script-src 'self'; object-src 'self') — no remote code, no eval.
All data stays in chrome.storage.local (versioned schema, see
m9-local-storage.md). Nothing is transmitted anywhere.
