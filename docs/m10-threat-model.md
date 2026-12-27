# M10 threat model

Assets: user's PGNs/FENs/local settings (device-local), engine binary
integrity, extension update integrity.
Adversaries: malicious web pages (must be unable to reach extension —
structurally prevented: no hosts/content scripts), malicious PGN/FEN
files (parser must fail safely, no code execution, no unbounded
allocation), supply-chain (pinned deps, lockfiles), local profile
tamper (storage corruption handled by normalize-to-defaults).

Out of scope: OS/browser compromise, malicious extension-package
substitution (checksums mitigate), user misuse of the tool itself.
The extension is a standalone offline workspace by design; there is
no server, account, or telemetry surface to attack.
