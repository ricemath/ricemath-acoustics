// Replays the R lines of fixture_results (native build) through the module; same bits needed.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const api = await import(join(here, '../js/acoustics.js'));
const imports = Object.keys(api).sort().join(' ');
if (imports !== 'AcousticsError STATUS load') {
  console.error(`wasm replay: unexpected import list: ${imports}`);
  process.exit(1);
}
const [wasmPath, tsvPath] = process.argv.slice(2);
const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
if (WebAssembly.Module.imports(module).length) throw new Error('module has imports');
const m = await api.load(module);
const bits = (x) => new BigUint64Array(new Float64Array([x]).buffer)[0].toString(16).padStart(16, '0');
const parse = (field) => field === '-' ? [] : field.split(',').map((h) => {
  const b = new BigUint64Array([BigInt(`0x${h}`)]);
  return new Float64Array(b.buffer)[0];
});
const closed = new Set(readFileSync(join(here, '../../docs/withdrawn.txt'), 'utf8').split('\n')
  .filter((l) => l.trim() && !l.startsWith('#')).map((l) => l.split('\t')[0]));
const diffs = [];
let count = 0, end = -1;
const seen = new Set();
const fresh = new Map(), bad = new Map();
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  if (!line.startsWith('R\t')) continue;
  const [, type, id, kase, args, results, status, detail, capacities] = line.split('\t');
  count++;
  const key = `${type}:${id}`;
  if (kase.startsWith('fresh:')) fresh.set(key, (fresh.get(key) ?? 0) + 1);
  if (kase.startsWith('fresh-bad:')) bad.set(key, (bad.get(key) ?? 0) + 1);
  seen.add(Number(id));
  let got, gotStatus = 0, gotDetail = '-';
  try {
    if (capacities) {
      const [output, state = 0] = capacities.split(',').map(Number);
      m.exports.rm_acoustics_wasm_buffers(output, state);
    }
    got = m[type].call(m.functionNames[Number(id)], parse(args));
  } catch (e) {
    if (!(e instanceof api.AcousticsError)) throw e;
    got = []; gotStatus = e.status; gotDetail = e.input || '-';
  }
  const want = parse(results);
  const same = gotStatus === Number(status) && gotDetail === detail &&
    got.length === want.length && got.every((x, i) => bits(x) === bits(want[i]));
  if (!same) diffs.push(`${kase} ${type} ${m.functionNames[Number(id)]}: want ${status} ${detail} ${results}; got ${gotStatus} ${gotDetail} ${got.map(bits).join(',')}`);
}
// Numbers 63 and up (recording levels, loudness) are replayed against the reference files by recording.mjs.
const missing = m.functionNames.map((_, i) => i).filter((i) => i < 63 && !seen.has(i) && !closed.has(m.functionNames[i]));
if (end !== count) diffs.push(`count ${count} differs from END ${end}`);
if (missing.length) diffs.push(`no line for function numbers ${missing.join(',')}`);
for (const type of ['f64', 'f32']) for (let id = 0; id < 63; id++) {
  if (closed.has(m.functionNames[id])) continue;
  const key = `${type}:${id}`;
  if ((fresh.get(key) ?? 0) < 20 || (bad.get(key) ?? 0) !== 5)
    diffs.push(`fresh coverage ${key}: ${fresh.get(key) ?? 0} values, ${bad.get(key) ?? 0} bad inputs`);
}
// Two named members against `call`.
const same = (a, b) => a.length === b.length && a.every((x, i) => bits(x) === bits(b[i]));
const checks = [
  [m.f64.dbFromPowerRatio(2.5), m.f64.call('db_from_power_ratio', [2.5])[0]],
  [m.f32.exposureLevelFromLeq(70, 8), m.f32.call('exposure_level_from_leq', [70, 8])[0]],
];
for (const [a, b] of checks) if (!same([a], [b])) diffs.push(`member differs from call: ${a} ${b}`);
if (diffs.length) {
  for (const d of diffs.slice(0, 20)) console.error(d);
  console.error(`wasm replay: ${diffs.length} differences (first 20 printed above)`);
  process.exit(1);
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
