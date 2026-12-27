# M10.R1 packaging report (fresh packages)

Regenerated after all M10.R1 code changes (old M10 checksums retired):
- titan-extension-0.1.0.zip (315776 bytes)
  SHA-256 E4120B1E2294AFF343A6311EE1D92009E9486B2E300ED360BFEDE47473C84BF9
- titan-web-0.1.0.zip (315364 bytes)
  SHA-256 0A110E4D9DD49735808B61E6C6CFB03CF2B0164B13FD208586657207693937CD

Contents verified: manifest (MV3, sidePanel+storage, no hosts),
background.js SW, icons, index.html; worker JS + wasm assets present;
extraction into a clean directory verified (12 files, manifest +
background present). No secrets, no source maps, no test fixtures.
Packages remain local build products (gitignored), nothing published.
