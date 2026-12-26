import { readFileSync } from 'node:fs';
import { AcousticsError, load } from './acoustics.js';

const { f64 } = await load(readFileSync(process.argv[2]));
console.log(`Power ratio 10: ${f64.dbFromPowerRatio(10)} dB`);
console.log(`Sound speed at 293.15 K: ${f64.speedOfSoundAir(293.15)} m/s`);
console.log(`Amplitude ratio 2: ${f64.dbFromAmplitudeRatio(2)} dB`);
console.log(`Absorption area: ${f64.absorptionArea([10, 20], [0.2, 0.5])} m^2`);
try {
  f64.airDensity(293.15, -1);
} catch (error) {
  if (!(error instanceof AcousticsError)) throw error;
  console.log(`Error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
