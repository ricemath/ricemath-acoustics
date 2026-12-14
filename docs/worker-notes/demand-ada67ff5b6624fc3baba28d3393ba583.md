Plan: add excel/ TS package (engine, 4 air functions, eslint config, dispatch test), Excel gate steps, AGENTS item.
Gate tools are required (owner 2026-12-04): a missing tool fails and names the tool; missing optional files (addin.mjs, manifest) print SKIPPED.
All files written and committed. Prettier, tsc, eslint, node --test and the gate could not be run: the shell refused those commands.
Next run: run prettier --write on excel/, then tsc, eslint, build the wasm target, run the Node test, then the gate.
