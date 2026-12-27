# M10.R1 npm audit

Before: 29 advisories (2 low, 19 moderate, 2 high, 6 critical by raw
severity counts) in the dev vite/vitest chain; prod clean.
After remediation (vite ^6.4.6, vitest ^4.1.12 in web+extension):
`pnpm audit` → **No known vulnerabilities found**; `pnpm audit --prod`
→ clean. Direct paths: vitest chain (tinypool/@vitest/mocker) and
vite ≤6.4.3 advisories — all resolved by the bumps above; verified by
rerunning audit + full typecheck/lint/vitest/builds.
