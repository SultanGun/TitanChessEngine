import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

const here = dirname(fileURLToPath(import.meta.url));

/** Copy WASM bindgen assets (web app's generated dir is the source). */
function copyWasmAssets(): Plugin {
  return {
    name: "titan-ext-copy-wasm",
    closeBundle() {
      const srcDir = resolve(here, "../web/src/workers/wasm");
      const destDir = resolve(here, "dist/assets/wasm");
      mkdirSync(destDir, { recursive: true });
      for (const file of ["titan_wasm.js", "titan_wasm_bg.wasm"]) {
        const src = resolve(srcDir, file);
        if (!existsSync(src)) {
          throw new Error(`missing WASM asset ${src}`);
        }
        copyFileSync(src, resolve(destDir, file));
      }
      // background service worker (plain module, no bundling needed)
      copyFileSync(resolve(here, "src/background.ts"), resolve(here, "dist/background.js"));
      copyFileSync(resolve(here, "public/manifest.json"), resolve(here, "dist/manifest.json"));
    },
  };
}

export default defineConfig({
  plugins: [react(), copyWasmAssets()],
  worker: { format: "es" },
  build: {
    rollupOptions: {
      input: {
        index: resolve(here, "index.html"),
      },
    },
  },
});
