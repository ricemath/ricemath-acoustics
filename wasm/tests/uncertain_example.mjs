// Example of the uncertainty section of wasm/js/README.md; prints the output that the section shows.
import { readFileSync } from 'node:fs';
import { load } from '../js/acoustics.js';

const m = await load(readFileSync(process.argv[2]));
const plain = m.f64.airDensity(293.15, 101325);
const r = m.f64.airDensity({ value: 293.15, stdDev: 0.5 }, { value: 101325, stdDev: 100 });
console.log(plain.toFixed(4));
console.log(r.value.toFixed(4), r.stdDev.toFixed(5), r.gradient.map((g) => g.toExponential(3)).join(' '));
// Correlated inputs: add the cross term of the gradient yourself.
const [gt, gp] = r.gradient, rho = 0.5;
const variance = (gt * 0.5) ** 2 + (gp * 100) ** 2 + 2 * rho * gt * gp * 0.5 * 100;
console.log(Math.sqrt(variance).toFixed(5));
