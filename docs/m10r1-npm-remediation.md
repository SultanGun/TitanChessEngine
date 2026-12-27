# M10.R1 npm remediation

Changes: `vite` ^6.0.0 → ^6.4.6 and `vitest` ^2.1.0 → ^4.1.12 in
`@titan/web` and `@titan/extension` devDependencies; lockfile
regenerated. No suppression/overrides used. Post-change verification:
pnpm audit (full+prod) clean, strict typecheck, lint, vitest (27 web +
4 extension), production builds of web and extension — all pass.
Remaining advisories: none.
