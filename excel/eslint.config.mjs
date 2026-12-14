// ESLint flat config: typescript-eslint strict and stylistic, type checked.
// The tools sit under one npm prefix on the host (RICEMATH_JS_TOOLS); the gate never installs them.
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = new URL(".", import.meta.url).pathname;
const config = ts.readConfigFile(join(here, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, here);
const program = ts.createProgram({
  rootNames: [...parsed.fileNames, ...ts.sys.readDirectory(join(here, "tests"), [".ts"])],
  options: {
    ...parsed.options,
    types: ["node"],
    typeRoots: [join(prefix, "node_modules/@types")],
  },
});

export default tseslint.config(
  { files: ["src/**/*.ts", "tests/**/*.ts"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: here,
      },
    },
    rules: {
      "no-warning-comments": ["error", { terms: ["todo", "fixme", "xxx"], location: "anywhere" }],
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
