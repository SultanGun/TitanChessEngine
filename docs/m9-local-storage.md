# M9 local storage

Single key `titan.ext.v1` in chrome.storage.local:
`{ schema: 1, settings: {depth, maxNodes, orientation},
savedPositions: string[] (FENs, capped 50),
recentGames: {white, black, result, importedAt}[] (capped 20) }`.

Migration: absent/low schema → defaults merged (schema bump path
documented here; only v1 exists). Corruption: unparsable/wrong-shape
payload → reset to defaults, error surfaced, no crash (unit-tested).
Quota: selections are small; chrome.storage.local quota (~10 MB) is
never approached with capped arrays; write failures are caught and
reported. Web storage fallback (localStorage) keeps the web app working
outside an extension context. No data leaves the device.
