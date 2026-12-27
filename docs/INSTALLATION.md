# Installation

## Prerequisites
Rust stable (wasm32 target), Node 22+, pnpm 9, wasm-bindgen CLI 0.2.130.

## Build from source
```
cargo build --release -p titan-wasm --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir apps/web/src/workers/wasm \
  target/wasm32-unknown-unknown/release/titan_wasm.wasm
pnpm install --frozen-lockfile
pnpm --filter @titan/web run build
pnpm --filter @titan/extension run build
```
On Windows without MSVC tools, use the windows-gnu Rust toolchain.

## Web app
Serve `apps/web/dist` with any static server (correct
`application/wasm` MIME for .wasm). Or `pnpm --filter @titan/web exec vite preview`.

## Extension (unpacked)
1. Build as above.
2. Chrome → chrome://extensions → Developer mode → Load unpacked →
   select `apps/extension/dist`.
3. Click the TITAN action → side panel opens.
Permissions requested: sidePanel + storage only. No page access.

## Uninstall
Remove the extension in chrome://extensions (local data in
chrome.storage.local is cleared with it), or delete the dist folders.
Web app: delete the served directory.
