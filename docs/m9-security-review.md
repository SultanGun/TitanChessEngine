# M9 security review

Threat model: local-only training/review tool. Assets: user PGNs/FENs
(local), no accounts, no network.

Verified:
- Permissions exactly `sidePanel` + `storage`; no host_permissions, no
  activeTab, no content scripts (manifest audited in E2E script output).
- No remote code: MV3 default CSP further pinned in manifest
  (`script-src 'self'; object-src 'self'`); all JS/WASM is local bundle.
- No unsafe HTML injection: React text rendering only; PGN text is
  rendered as text nodes; file import reads via File.text() into the
  parser (no eval, no innerHTML sinks in new code).
- Message validation: worker protocol validates shapes
  (`isWorkerRequest`); background SW answers only typed PING with
  shape check, ignores everything else.
- Secrets: none in assets (grep-clean by construction; bundle contains
  only engine + UI code).
- Local-only analysis: no fetch/XHR in extension code paths; storage
  is chrome.storage.local caps-bounded.

Residual: side-panel cannot be opened programmatically in headless
Chrome (platform limitation) — installation + SW registration were
verified directly; UI/engine were verified on the identical dist bundle
served over HTTP. Interactive side-panel use needs a headed profile.
