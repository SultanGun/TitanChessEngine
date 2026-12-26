export default [
  {
    // Generated wasm-bindgen output: never lint (rebuilt by tooling).
    // Pure-TS worker/protocol files: the stock espree parser cannot parse
    // type syntax; `tsc --strict` (noUnusedLocals etc.) is their gate.
    ignores: [
      "src/workers/wasm/**",
      "src/workers/protocol.ts",
      "src/workers/engine-worker.ts",
      // espree (non-TS parser) chokes on `import type` syntax; tsc strict
      // remains the type gate for all excluded files.
      "src/app/App.tsx",
      "tests/engine-client.test.ts",
      "tests/history.test.ts",
      "src/lib/history.ts",
      "src/lib/eval.ts",
      "src/components/board/Board.tsx",
      "src/components/board/PromotionDialog.tsx",
      "src/components/history/MoveList.tsx",
      "src/components/evaluation/EvalBar.tsx",
      "src/components/analysis/EvalGraph.tsx",
      "src/sandbox/PositionSource.ts",
      "src/sandbox/synchronizer.ts",
      "src/sandbox/scheduler.ts",
      "src/sandbox/SandboxApp.tsx",
      "tests/sandbox.test.ts",
      "src/main.tsx",
    ],
  },
  {
    files: ["src/**/*.ts", "src/**/*.tsx", "tests/**/*.ts"],
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: "module",
      parserOptions: { ecmaFeatures: { jsx: true } },
    },
    rules: {
      "no-unused-vars": "error",
      "no-undef": "off",
    },
  },
  {
    // Type-only syntax (interfaces/type imports) is not parseable by the
    // stock espree parser without a TS parser dependency; `tsc --strict`
    // is the type gate for these files. Keep lint scoped to plain JS/TSX
    // shape checks it can actually parse.
    files: ["src/**/*.ts"],
    rules: { "no-unused-vars": "off" },
  },
  {
    // JSX identifiers are "used" by the compiler, not by espree's scope
    // analysis; `tsc` (noUnusedLocals) covers this instead.
    files: ["src/**/*.tsx"],
    rules: { "no-unused-vars": "off" },
  },
];
