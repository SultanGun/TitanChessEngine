# Known limitations (0.1.0)

- Evaluation is material + published PST values (untuned); no strength
  measurement (no self-play/SPRT) has been run — do not quote Elo.
- Search: no aspiration windows, TT is per-search only, immutable
  make_move caps NPS (~0.2–0.7M native).
- Cancellation latency ≤ one depth slice (browser WASM synchronous).
- PGN variations preserved but not replayed; `--`/`%` lines rejected.
- No clocks/opening book/multi-PV; UCI clocks unsupported.
- Extension side-panel open could not be automated headless/headed via
  CDP (platform limit); manual headed verification steps in
  INSTALLATION.md.
- `nps 0` on sub-millisecond iterations (cosmetic).
- Dev-only npm advisories exist (prod audit clean); schedule a tested
  vite/vitest bump separately.
