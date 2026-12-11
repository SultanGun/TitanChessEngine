export default [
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
    // JSX identifiers are "used" by the compiler, not by espree's scope
    // analysis; `tsc` (noUnusedLocals) covers this instead.
    files: ["src/**/*.tsx"],
    rules: { "no-unused-vars": "off" },
  },
];
