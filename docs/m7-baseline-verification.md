# M7 baseline verification (actually executed at audit)

- `cargo test --workspace` → exit 0, 92 passed (perft startpos
  20/400/8902/197281 unchanged).
- `pnpm run test:web` → 13 passed.
- HEAD `3f59646`, branch `main`, tree clean before M7 work.
- M6 TT bench reference: startpos d5 TT-on 970823 nodes vs off 2063507
  (identical score/move), medians of 3.
