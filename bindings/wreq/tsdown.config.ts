import { fileURLToPath } from "node:url";
import { defineConfig } from "tsdown";

const nativeRequireCjs = fileURLToPath(new URL("./src/native-require-cjs.ts", import.meta.url));

export default defineConfig([
  {
    entry: ["src/wreq.ts"],
    format: "esm",
    dts: true,
    sourcemap: false,
    clean: true,
    target: "node20",
    platform: "node",
    fixedExtension: false,
    outDir: "dist",
    deps: {
      neverBundle: [/\\.node$/],
      alwaysBundle: ["./types.js", "./profiles.js"],
    },
    outputOptions: {
      exports: "named",
    },
  },
  {
    entry: ["src/wreq.ts"],
    format: "cjs",
    dts: false,
    sourcemap: false,
    target: "node20",
    platform: "node",
    outDir: "dist",
    alias: {
      "./native-require.js": nativeRequireCjs,
    },
    deps: {
      neverBundle: [/\\.node$/],
      alwaysBundle: ["./types.js", "./profiles.js"],
    },
    outExtensions: () => ({
      js: ".cjs",
    }),
    outputOptions: {
      exports: "named",
    },
  },
]);
