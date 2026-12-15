import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import {
  airDensity,
  dbSum,
  eyringReverberationTime,
  massLawNormal,
  rectangularModeFrequency,
  speedOfSoundAir,
} from "../src/functions.ts";

/** One cell as an Excel user sees it: a number with 12 significant digits, or an error text. */
function show(formula: string, run: () => number): string {
  try {
    return `${formula.padEnd(60)} ${run().toPrecision(12)}`;
  } catch (error) {
    return `${formula.padEnd(60)} ${error instanceof Error ? error.message : String(error)}`;
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: node example.ts <acoustics.wasm>");
}
setEngine(await load(await readFile(path)));

const lines = [
  show("=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)", () => speedOfSoundAir(293.15)),
  show("=ACOUSTICS.AIR_DENSITY(293.15, 101325)", () => airDensity(293.15, 101325)),
  show("=ACOUSTICS.DB_SUM(A1:A3)", () => dbSum([[60], [60], [60]])),
  show("=ACOUSTICS.MASS_LAW_NORMAL(10, 1000, 413.3)", () => massLawNormal(10, 1000, 413.3)),
  show("=ACOUSTICS.EYRING_REVERBERATION_TIME(200, 190, 0.2, 343, 0)", () =>
    eyringReverberationTime(200, 190, 0.2, 343, 0),
  ),
  show("=ACOUSTICS.SPEED_OF_SOUND_AIR(-5)", () => speedOfSoundAir(-5)),
  show("=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY(A1:B1, C1:E1, 343)", () =>
    rectangularModeFrequency([[5, 4]], [[1, 0, 0]], 343),
  ),
];
console.log(lines.join("\n"));
