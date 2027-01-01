// The names of acoustics.js, acoustics.d.ts and package.json agree.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const js = join(dirname(fileURLToPath(import.meta.url)), '../js');
const read = (name) => readFileSync(join(js, name), 'utf8');
const fail = (text) => { console.error(`types check: ${text}`); process.exit(1); };
const source = read('acoustics.js');
if (/export\s*\{|export\s+default/.test(source)) fail('acoustics.js uses `export {` or `export default`');
const declared = (re, text) => [...text.matchAll(re)].map((x) => x[1]).sort();
const values = declared(/^export (?:async )?(?:const|function|class) (\w+)/gm, source);
const actual = Object.keys(await import(join(js, 'acoustics.js'))).sort();
if (values.join() !== actual.join()) fail(`value exports ${values} differ from the module ${actual}`);
const dts = read('acoustics.d.ts');
const typed = declared(/^export (?:declare )?(?:const|function|class) (\w+)/gm, dts);
for (const n of actual) if (!typed.includes(n)) fail(`${n} has no declaration`);
for (const n of typed) if (!actual.includes(n)) fail(`${n} is declared but not exported`);
const api = await import(join(js, 'acoustics.js'));
const members = /interface Functions(?: extends NumberForms)?\s*\{([\s\S]*?)\n\}/.exec(dts);
if (!members) fail('no interface Functions in acoustics.d.ts');
const forms = /interface NumberForms\s*\{([\s\S]*?)\n\}/.exec(read('number-forms.d.ts'));
if (!forms) fail('no interface NumberForms');
const names = [...new Set([...(members[1] + forms[1]).matchAll(/^\s*(?:readonly )?(\w+)\s*[(:]/gm)].map((x) => x[1]))].sort();
const wasm = process.argv[2];
let keys;
if (wasm) keys = Object.keys((await api.load(readFileSync(wasm))).f64).sort();
else {
  const { NUMBER_FORMS } = await import('../js/number-forms.js');
  keys = [...source.matchAll(/^\s*\['(\w+)', '\w+', '/gm)].map((x) => x[1]).concat('call');
  for (const [member, , , single, ratio] of NUMBER_FORMS) {
    if (single) keys.push(`${member}F32`);
    if (ratio !== '-') keys.push(`${member}Ratio`);
  }
  keys.sort();
}
if (names.join() !== keys.join()) fail(`Functions ${names.filter((n) => !keys.includes(n))} / ${keys.filter((n) => !names.includes(n))} differ from f64`);
const pkg = JSON.parse(read('package.json'));
if ('private' in pkg) fail('package.json has a "private" key; the package is published');
if (pkg.name !== '@ricemath/acoustics') fail(`package.json name ${pkg.name} is not @ricemath/acoustics`);
const cargo = readFileSync(join(js, '../../Cargo.toml'), 'utf8');
const crate = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(cargo);
if (!crate || pkg.version !== crate[1]) fail(`package.json version ${pkg.version} differs from Cargo.toml ${crate && crate[1]}`);
for (const f of ['acoustics.js', 'acoustics.d.ts', 'acoustics.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
  if (!(pkg.files || []).includes(f)) fail(`package.json "files" does not name ${f}`);
}
if (pkg.publishConfig?.access !== 'public') fail('package.json publishConfig.access is not public');
for (const k of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) if (pkg[k]) fail(`package.json has ${k}`);
console.log(`types check: ${actual.length} value exports, ${names.length} members of Functions`);
