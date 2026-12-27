import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import react from "@vitejs/plugin-react";
import * as esbuild from "esbuild";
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
      copyFileSync(resolve(here, "public/manifest.json"), resolve(here, "dist/manifest.json"));
    },
  };
}

/**
 * Transpile the MV3 background service worker TS → JS at build time.
 * (Previously the raw .ts was copied verbatim, producing a service
 * worker Chrome cannot parse — "Unexpected strict mode reserved word".)
 */
function transpileBackground(): Plugin {
  return {
    name: "titan-ext-background",
    async closeBundle() {
      await esbuild.build({
        entryPoints: [resolve(here, "src/background.ts")],
        outfile: resolve(here, "dist/background.js"),
        bundle: false,
        format: "esm",
        target: "es2022",
        platform: "browser",
      });
    },
  };
}

export default defineConfig({
  plugins: [react(), copyWasmAssets(), transpileBackground()],
  worker: { format: "es" },
  build: {
    rollupOptions: {
      input: {
        index: resolve(here, "index.html"),
      },
    },
  },
});
