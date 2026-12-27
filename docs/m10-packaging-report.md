# M10 packaging report

Artifacts in dist-release/ (sizes measured):
- titan-extension-0.1.0.zip (315738 bytes)
  SHA-256 AC4E9C02E4BA1F4AAC246162DB45061F5F2E545F62197B19CF51C23473A8524D
- titan-web-0.1.0.zip (315324 bytes)
  SHA-256 7BFF5833C5F114D9500A0CCD7BA15DF0992874B2D31E686B99923F0272355B30

Contents audit (extension dist): manifest.json (MV3, sidePanel+storage
only), background.js, icons, index.html, assets (worker JS, main JS/CSS,
wasm ×2 paths). No source maps, no .env/secrets/test fixtures.
Web dist equivalently clean. dist-release/ itself is a local build
product (not committed).
