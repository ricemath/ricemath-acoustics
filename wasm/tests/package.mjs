// npm package test (node --test, under 1 minute): npm pack of wasm/js, install of the tarball
// offline into a temporary folder, then load() with no argument and load(bytes) of the installed
// package against the recorded fixture results.
// Needs: wasm/build-npm.sh output in wasm/js/, and the fixture results of the native build
// (RICEMATH_ACOUSTICS_RESULTS, default target/wasm/fixture_results.tsv).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const pkgDir = join(root, 'wasm', 'js');
const manifest = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const results = process.env.RICEMATH_ACOUSTICS_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
const npm = (args, cwd) => execFileSync('npm', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

test('package.json is publishable and matches the root Cargo.toml version', () => {
  assert.equal('private' in manifest, false);
  assert.equal(manifest.name, '@ricemath/acoustics');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m);
  assert.ok(cargo, 'root Cargo.toml has a version');
  assert.equal(manifest.version, cargo[1]);
  for (const f of ['acoustics.js', 'acoustics.d.ts', 'acoustics.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    assert.ok(manifest.files.includes(f), `files names ${f}`);
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.repository.directory, 'wasm/js');
});

test('package.json repository, homepage, bugs and keywords name the root Cargo.toml repository', () => {
  const cargoRepo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^repository = "([^"]+)"/m);
  assert.ok(cargoRepo, 'root Cargo.toml has a repository');
  const repo = cargoRepo[1];
  assert.equal(manifest.repository?.url, `git+${repo}.git`, 'field repository.url names the root Cargo.toml repository');
  assert.ok(String(manifest.homepage).startsWith(repo), 'field homepage starts with the root Cargo.toml repository');
  assert.ok(String(manifest.bugs?.url).startsWith(repo), 'field bugs.url starts with the root Cargo.toml repository');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.includes('webassembly') && manifest.keywords.includes('wasm'),
    'field keywords includes webassembly and wasm');
});

test('build-npm.sh output is in wasm/js and git-ignored', () => {
  for (const f of ['acoustics.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, f)), `wasm/js/${f} exists (run wasm/build-npm.sh)`);
    // git check-ignore exits 0 when the path is ignored.
    execFileSync('git', ['-C', root, 'check-ignore', '-q', `wasm/js/${f}`]);
  }
  assert.deepEqual(readFileSync(join(pkgDir, 'LICENSE-MIT')), readFileSync(join(root, 'LICENSE-MIT')));
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded results', () => {
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-npm-'));
  try {
    const [packed] = JSON.parse(npm(['pack', '--json', '--pack-destination', tmp], pkgDir));
    const listed = packed.files.map((f) => f.path).sort();
    assert.ok(listed.includes('acoustics.wasm'), 'tarball lists acoustics.wasm');
    const allowed = new Set(['package.json', ...manifest.files]);
    assert.deepEqual(listed.filter((f) => !allowed.has(f)), [], 'no file outside the "files" list');
    for (const f of listed) {
      const text = execFileSync('tar', ['-xzOf', join(tmp, packed.filename), `package/${f}`],
        { encoding: 'latin1', maxBuffer: packed.unpackedSize + 1 });
      assert.equal(text.includes('ricemath-acoustics-rust'), false, `tarball file ${f} does not contain ricemath-acoustics-rust`);
    }
    console.log(`npm pack file list: ${listed.join(' ')}`);

    const app = join(tmp, 'app');
    execFileSync('mkdir', [app]);
    writeFileSync(join(app, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
    npm(['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);

    // First R line of f64 type with status 0 from the recorded results.
    const line = readFileSync(results, 'utf8').split('\n')
      .map((l) => l.split('\t')).find((r) => r[0] === 'R' && r[1] === 'f64' && r[6] === '0');
    assert.ok(line, `an f64 result line with status 0 in ${results}`);
    writeFileSync(join(app, 'probe.mjs'), `
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { load } from '@ricemath/acoustics';
const hex = (f) => f === '-' ? [] : f.split(',').map((h) => new Float64Array(new BigUint64Array([BigInt('0x' + h)]).buffer)[0]);
const bits = (x) => new BigUint64Array(new Float64Array([x]).buffer)[0].toString(16).padStart(16, '0');
const [id, args] = JSON.parse(process.argv[2]);
const wasm = new URL('./node_modules/@ricemath/acoustics/acoustics.wasm', import.meta.url);
const out = [];
for (const m of [await load(), await load(await readFile(wasm))]) {
  assert.equal(m.f64.wavelengthF32(340, 1000), Math.fround(0.34));
  assert.deepEqual(m.f64.wavelengthRatio(340n, 1000n), { num: 17n, den: 50n });
  out.push(m.f64.call(m.functionNames[id], hex(args)).map(bits).join(','));
}
console.log(JSON.stringify(out));
`);
    const got = JSON.parse(execFileSync(process.execPath, ['probe.mjs', JSON.stringify([Number(line[2]), line[4]])],
      { cwd: app, encoding: 'utf8' }));
    assert.deepEqual(got, [line[5], line[5]], `case ${line[3]}: load() and load(bytes) give the recorded bits`);
  } finally {
    rmSync(tmp, { recursive: true });
  }
});
