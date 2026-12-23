import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

const here = dirname(fileURLToPath(import.meta.url));

/**
 * Copy generated wasm-bindgen output into dist next to the worker bundle
 * so the worker's relative `./wasm/titan_wasm.js` + `.wasm` resolve at
 * runtime (`new URL(..., import.meta.url)` semantics inside the worker).
 * Source of truth stays `src/workers/wasm/` (gitignored, rebuilt by CI).
 */
function copyWasmAssets(): Plugin {
  return {
    name: "titan-copy-wasm-assets",
    closeBundle() {
      const srcDir = resolve(here, "src/workers/wasm");
      const destDir = resolve(here, "dist/assets/wasm");
      mkdirSync(destDir, { recursive: true });
      for (const file of ["titan_wasm.js", "titan_wasm_bg.wasm"]) {
        const src = resolve(srcDir, file);
        if (!existsSync(src)) {
          throw new Error(
            `missing WASM asset ${src} — run the titan-wasm build + wasm-bindgen first (see docs/m4-wasm-api.md)`,
          );
        }
        copyFileSync(src, resolve(destDir, file));
      }
    },
  };
}

export default defineConfig({
  plugins: [react(), copyWasmAssets()],
  worker: {
    format: "es",
  },
});
