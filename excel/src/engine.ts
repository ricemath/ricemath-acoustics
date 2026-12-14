import type { Acoustics } from "../../wasm/js/acoustics.d.ts";
import { AcousticsError, STATUS } from "../../wasm/js/acoustics.js";

/** Excel error codes the custom functions return. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Builds an Excel error; part 4 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Acoustics | undefined;

let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Sets the loaded wasm engine. */
export function setEngine(value: Acoustics): void {
  current = value;
}

/** Returns the engine; throws before `setEngine`. */
export function engine(): Acoustics {
  if (current === undefined) {
    throw new Error("the acoustics engine is not loaded: call setEngine first");
  }
  return current;
}

/** Sets the function that builds Excel errors. */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** Runs `fn`; maps `AcousticsError` to an Excel error, other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof AcousticsError) {
      const named = error.input === "" ? error.reason : `${error.input}: ${error.reason}`;
      const numeric = error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE;
      throw makeError(numeric ? "#NUM!" : "#VALUE!", named);
    }
    throw error;
  }
}
