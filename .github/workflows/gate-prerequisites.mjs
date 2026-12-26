// Isolated gate prerequisites and workflow action pin checks.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc',
  'go', 'gofumpt', 'goimports', 'golangci-lint', 'nm', 'node', 'ruff',
  'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const target = 'thumbv7em-none-eabihf';

function sandbox(t) {
  const dir = mkdtempSync(join(tmpdir(), 'acoustics-gate-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function runPrerequisites(t, { missing, targets = `${target}\nx86_64-pc-windows-gnu`, rustupFails = false } = {}) {
  const dir = sandbox(t);
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  mkdirSync(join(dir, 'tools'));
  copyFileSync(join(root, 'tools/gate.sh'), join(dir, 'tools/gate.sh'));
  // dirname is shell infrastructure, outside the tested prerequisite list.
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const name of tools) {
    if (name === missing) continue;
    let body = 'exit 0';
    if (name === 'cargo') body = 'echo "unexpected cargo invocation" >&2\nexit 73';
    if (name === 'rustup') {
      body = rustupFails ? 'exit 9' : `printf '%s\\n' '${targets}'`;
    }
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  return spawnSync('/bin/bash', [join(dir, 'tools/gate.sh')], {
    env: { HOME: dir, PATH: bin }, encoding: 'utf8', timeout: 3000,
  });
}

function assertFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, (t) => {
    assertFailure(runPrerequisites(t, { missing: tool }), `required tool ${tool} is not installed`);
  });
}

test('Given a missing target, when the gate runs, then it explains how to install it', (t) => {
  assertFailure(runPrerequisites(t, { targets: `${target}-extra` }),
    `required Rust target ${target} is not installed (rustup target add ${target})`);
});

test('Given failing rustup, when the gate runs, then target discovery fails explicitly', (t) => {
  assertFailure(runPrerequisites(t, { rustupFails: true }), 'cannot list installed Rust targets');
});

test('Given all prerequisites, when the gate runs, then it reaches cargo component checks', (t) => {
  const result = runPrerequisites(t);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required Rust component rustfmt is not installed/);
});

function runPins(t, workflow) {
  const dir = sandbox(t);
  if (workflow !== undefined) {
    mkdirSync(join(dir, '.github/workflows'), { recursive: true });
    if (workflow !== null) writeFileSync(join(dir, '.github/workflows/ci.yml'), workflow);
  }
  const label = 'step "workflow actions are pinned by full commit hash"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate must contain the action pin check');
  const end = gate.indexOf('\nstep ', start + label.length);
  assert.ok(end > start, 'action pin check must precede another step');
  const script = 'set -euo pipefail\nstep() { :; }\n' +
    'fail() { printf "gate: ERROR: %s\\n" "$*" >&2; exit 1; }\n' + gate.slice(start, end);
  return spawnSync('/bin/bash', ['-c', script], {
    cwd: dir, encoding: 'utf8', timeout: 3000,
  });
}

for (const [name, workflow] of [
  ['no workflow folder', undefined],
  ['an empty workflow folder', null],
  ['a workflow without actions', 'name: CI\n'],
  ['a full action hash and tag', 'steps:\n  - uses: actions/checkout@' + 'a'.repeat(40) + ' # v4\n'],
  ['an action subpath', 'steps:\n  - uses: owner/repo/path@' + 'B'.repeat(40) + ' # v1\n'],
]) {
  test(`Given ${name}, when action pins are checked, then they pass`, (t) => {
    const result = runPins(t, workflow);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
}

for (const uses of [
  'actions/checkout@v4',
  'actions/checkout@' + 'a'.repeat(39) + ' # v4',
  'actions/checkout@' + 'a'.repeat(41) + ' # v4',
  'actions/checkout@' + 'a'.repeat(40),
  'actions/checkout@' + 'a'.repeat(40) + ' # ',
]) {
  test(`Given invalid uses ${uses}, when action pins are checked, then they fail`, (t) => {
    const result = runPins(t, `steps:\n  - uses: ${uses}\n`);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR:/);
  });
}

test('Given mandatory gate steps, when inspected, then only declared optional steps can skip', () => {
  const pythonStart = gate.indexOf('step "Python: ruff check');
  assert.ok(pythonStart >= 0);
  assert.deepEqual(gate.slice(pythonStart).split('\n')
    .filter((line) => line.includes('SKIPPED:')).map((line) => line.trim()), [
    'echo "SKIPPED: ruff is not installed; Python lint"',
    'echo "SKIPPED: pytest is not installed"',
    'echo "SKIPPED: maturin or pytest is not installed"',
    'echo "SKIPPED: Test2::V0 is not installed; Perl test syntax"',
    'echo "SKIPPED: perlcritic is not installed"',
    'echo "SKIPPED: perltidy is not installed"',
    'echo "SKIPPED: $module is not installed; Perl tests"',
    'echo "SKIPPED: excel/tools/addin.mjs does not exist yet"',
    'echo "SKIPPED: excel/manifest.xml does not exist yet"',
    'echo "SKIPPED: excel/tools/addin.mjs does not exist yet"',
  ]);
  const mandatory = gate.slice(0, pythonStart);
  for (const line of mandatory.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    assert.match(line, /SKIPPED: no (C|JavaScript) files/);
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|CGO_ENABLED=0 go test/);
});


for (const installed of [false, true]) {
  test(`Given Python tools ${installed ? 'installed' : 'absent'}, when optional steps run, then they report their outcome`, (t) => {
    const dir = sandbox(t);
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    symlinkSync('/usr/bin/mkdir', join(bin, 'mkdir'));
    const commands = {
      cargo: 'printf "Rust reference bits\\n"',
      python3: installed ? 'echo "pytest ran"' : 'exit 1',
    };
    if (installed) commands.ruff = 'echo "ruff ran"';
    for (const [name, body] of Object.entries(commands)) {
      const path = join(bin, name);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    const start = gate.indexOf('step "Python: ruff check');
    assert.ok(start >= 0);
    const result = spawnSync('/bin/bash', ['-c',
      'set -euo pipefail\nstep() { :; }\nJ="-j 2"\n' +
      gate.slice(start, gate.indexOf('\nstep "Python: wheel build', start)) +
      '\nprintf \"\\nGATE GREEN\\n\"\n'], {
      cwd: dir, env: { PATH: bin }, encoding: 'utf8', timeout: 3000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    if (installed) {
      assert.match(result.stdout, /ruff ran[\s\S]*ruff ran[\s\S]*pytest ran/);
      assert.doesNotMatch(result.stdout, /SKIPPED/);
    } else {
      assert.match(result.stdout, /SKIPPED: ruff is not installed; Python lint/);
      assert.match(result.stdout, /SKIPPED: pytest is not installed/);
    }
    assert.match(result.stdout, /GATE GREEN\n$/);
  });
}

for (const failing of ['check', 'format']) {
  test(`Given failing ruff ${failing}, when the Python gate stage runs, then the gate stops`, (t) => {
    const dir = sandbox(t);
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    const path = join(bin, 'ruff');
    writeFileSync(path, `#!/bin/bash\nif [ "$1" = ${failing} ]; then exit 1; fi\necho "ruff $1 ran"\n`);
    chmodSync(path, 0o755);
    const start = gate.indexOf('step "Python: ruff check');
    assert.ok(start >= 0);
    const result = spawnSync('/bin/bash', ['-c',
      'set -euo pipefail\nstep() { :; }\n' +
      gate.slice(start, gate.indexOf('\nstep "Python: package tests', start)) +
      '\nprintf "GATE GREEN\\n"\n'], {
      cwd: dir, env: { PATH: bin + ':/usr/bin:/bin' }, encoding: 'utf8', timeout: 3000,
    });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

function runReleaseFiles(t, citation, zenodo) {
  const dir = sandbox(t);
  writeFileSync(join(dir, 'CITATION.cff'), citation);
  writeFileSync(join(dir, '.zenodo.json'), zenodo);
  const label = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate must contain the release file check');
  const end = gate.indexOf('\nstep ', start + label.length);
  assert.ok(end > start, 'release file check must precede another step');
  return spawnSync('/bin/bash', ['-c', 'set -euo pipefail\nstep() { :; }\n' + gate.slice(start, end)], {
    cwd: dir, encoding: 'utf8', timeout: 3000,
  });
}

const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8');
const zenodo = readFileSync(join(root, '.zenodo.json'), 'utf8');

test('Given real release files, when checked, then blank owner metadata passes', (t) => {
  const result = runReleaseFiles(t, citation, zenodo);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, cff, json] of [
  ['CITATION DOI', citation + '\ndoi: "10.example/filled"\n', zenodo],
  ['Zenodo DOI', citation, JSON.stringify({ ...JSON.parse(zenodo), doi: '10.example/filled' })],
]) {
  test(`Given a filled ${name}, when release files are checked, then they fail`, (t) => {
    const result = runReleaseFiles(t, cff, json);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

for (const [name, cff, json] of [
  ['a filled CFF release date', citation + '\ndate-released: "2026-12-04"\n', zenodo],
  ['a filled author ORCID', citation + '\n  orcid: "filled"\n', zenodo],
  ['a null CFF DOI', citation + '\ndoi:\n', zenodo],
  ['a filled publication date', citation, JSON.stringify({ ...JSON.parse(zenodo), publication_date: '2026-12-04' })],
  ['a filled creator ORCID', citation, JSON.stringify({ ...JSON.parse(zenodo), creators: [{ orcid: 'filled' }] })],
  ['a mismatched title', citation, JSON.stringify({ ...JSON.parse(zenodo), title: 'other' })],
  ['an incorrect Zenodo license', citation, JSON.stringify({ ...JSON.parse(zenodo), license: 'MIT' })],
  ['an incorrect CFF license', citation.replace('MIT OR Apache-2.0', 'MIT'), zenodo],
  ['an incorrect CFF version', citation.replace('1.2.0', '1.1.0'), zenodo],
  ['a missing CFF title', citation.replace(/^title:.*\n/m, ''), zenodo],
  ['malformed JSON', citation, '{'],
  ['a JSON list', citation, '[]'],
  ['a missing creator list', citation, JSON.stringify({ ...JSON.parse(zenodo), creators: null })],
]) {
  test(`Given ${name}, when release files are checked, then they fail`, (t) => {
    const result = runReleaseFiles(t, cff, json);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test('Given explicit empty CFF owner fields, when release files are checked, then they pass', (t) => {
  const result = runReleaseFiles(t, citation + '\norcid: ""\ndoi: ""\ndate-released: ""\n', zenodo);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given the CI workflow, when inspected, then both events run setup, tests and the gate with pinned actions', (t) => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  const result = runPins(t, workflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24.04$/m);
  assert.equal((workflow.match(/uses:/g) ?? []).length, 4);
  for (const expected of ['toolchain: 1.100.1', 'components: clippy, rustfmt',
    'node-version: 22.22.1', "go-version: '1.26.11'", 'cache: false']) {
    assert.ok(workflow.includes(expected), expected);
  }
  const commands = [...workflow.matchAll(/^      - run: (.*)$/gm)].map((match) => match[1]);
  assert.deepEqual(commands, ['bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh']);
});

function runPerl(t, { missing, pod = 'ok', exception = '' } = {}) {
  const dir = sandbox(t);
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  mkdirSync(join(dir, 'perl/t'), { recursive: true });
  writeFileSync(join(dir, 'perl/Error.pm'), 'package Error;\n1;\n');
  writeFileSync(join(dir, 'perl/t/check.t'), exception + '\n1;\n');
  for (const name of ['find', 'grep', 'diff', 'mkdir']) {
    symlinkSync(`/usr/bin/${name}`, join(bin, name));
  }
  const commands = {
    perl: `for arg in "$@"; do
      if [ "$arg" = "-M${missing}" ]; then exit 1; fi
      if [[ "$arg" = -M* ]]; then exit 0; fi
      if [ "${missing}" = Test2::V0 ] && [[ "$*" = *"-c "* && "$arg" = *.t ]]; then exit 42; fi
    done
    exec /usr/bin/perl "$@"`,
    podchecker: pod === 'ok' ? 'echo "$*: pod syntax OK."' :
      `echo '*** ${pod.toUpperCase()}: diagnostic'; exit ${pod === 'status' ? 1 : 0}`,
    cargo: 'echo "cargo ran"',
    prove: 'echo "prove ran"',
    perlcritic: 'echo "perlcritic ran"',
    perltidy: 'for arg in "$@"; do f="$arg"; done; /usr/bin/cat "$f"',
  };
  for (const [name, body] of Object.entries(commands)) {
    if (name === missing) continue;
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  const start = gate.indexOf('\nPATH="$PATH:$HOME/perl5/bin"');
  assert.ok(start >= 0);
  const end = gate.indexOf('\nJS_TOOLS=', start);
  assert.ok(end > start, 'Perl checks must end before Excel setup');
  return spawnSync('/bin/bash', ['-c',
    'set -euo pipefail\nstep() { :; }\n' +
    'fail() { printf "gate: ERROR: %s\\n" "$*" >&2; exit 1; }\nJ="-j 2"\n' +
    gate.slice(start, end) + '\nprintf "GATE GREEN\\n"\n'], {
    cwd: dir, env: { HOME: dir, PATH: bin }, encoding: 'utf8', timeout: 3000,
  });
}

for (const missing of [undefined, 'FFI::Platypus=2.00', 'Test2::V0', 'perlcritic', 'perltidy']) {
  test(`Given Perl dependency ${missing ?? 'none'} missing, when Perl steps run, then available checks pass`, (t) => {
    const result = runPerl(t, { missing });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /GATE GREEN\n$/);
    if (missing) assert.ok(result.stdout.includes(`SKIPPED: ${missing}`), result.stdout);
    else assert.doesNotMatch(result.stdout, /SKIPPED/);
    if (missing?.includes('::')) assert.doesNotMatch(result.stdout, /cargo ran|prove ran/);
    else assert.match(result.stdout, /cargo ran[\s\S]*prove ran/);
  });
}

for (const pod of ['warning', 'error', 'status']) {
  test(`Given a POD ${pod}, when Perl checks run, then the gate fails`, (t) => {
    const result = runPerl(t, { pod });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: POD/);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

for (const exception of ['## no critic', '## no critic (Policy::Name)',
  '## no critic () -- reason', '## no critic (Policy::Name) -- reason']) {
  test(`Given ${exception} without perlcritic, when Perl checks run, then exception format is enforced`, (t) => {
    const result = runPerl(t, { missing: 'perlcritic', exception });
    assert.ifError(result.error);
    if (exception.endsWith('-- reason') && exception.includes('Policy::Name')) {
      assert.equal(result.status, 0, result.stdout + result.stderr);
    } else {
      assert.notEqual(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stderr, /lint exception needs named policies and a -- reason/);
    }
  });
}

function runPackage(t, list, exitCode = 0) {
  const dir = sandbox(t);
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  writeFileSync(join(dir, 'list.txt'), list);
  const cargo = join(bin, 'cargo');
  writeFileSync(cargo, `#!/bin/sh\ncat "${join(dir, 'list.txt')}"\nexit ${exitCode}\n`);
  chmodSync(cargo, 0o755);
  const label = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate must contain the crates.io package check');
  const end = gate.indexOf('\nstep ', start + label.length);
  assert.ok(end > start, 'crates.io package check must precede another step');
  return spawnSync('/bin/bash', ['-c', 'set -euo pipefail\nstep() { :; }\n' + gate.slice(start, end)], {
    cwd: dir, encoding: 'utf8', timeout: 10000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
}

let packageList;
function repositoryList() {
  if (packageList === undefined) {
    const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root, encoding: 'utf8', timeout: 50000,
    });
    assert.ifError(listed.error);
    assert.equal(listed.status, 0, listed.stderr);
    packageList = listed.stdout;
  }
  return packageList;
}

test('Given the package list of this repository, when checked, then it passes with count and size', (t) => {
  const result = runPackage(t, repositoryList());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /crates\.io package: \d+ files, archive \d+ bytes/);
});

test('Given an extra path tools/gate.sh, when the package is checked, then it fails and names it', (t) => {
  const result = runPackage(t, repositoryList() + 'tools/gate.sh\n');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when the package is checked, then it fails', (t) => {
  const list = repositoryList().split('\n').filter((line) => line.trim() !== 'LICENSE-MIT').join('\n');
  const result = runPackage(t, list);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
});

test('Given a failing cargo, when the package is checked, then it fails', (t) => {
  const result = runPackage(t, repositoryList(), 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
});

// Trusted publishing contract: no stored secret anywhere, id-token: write only in publish-crate,
// and CARGO_REGISTRY_TOKEN only from the short-lived token of the auth step, in the one publish step.
function releaseTokenProblems(release) {
  const problems = [];
  if (/secrets\./.test(release)) problems.push('secrets.');
  const check = release.slice(release.indexOf('\n  check:'), release.indexOf('\n  publish-crate:'));
  const publish = release.slice(release.indexOf('\n  publish-crate:'));
  if (/id-token/.test(check)) problems.push('id-token outside publish-crate');
  if (!/\n {4}permissions:\n {6}contents: read\n {6}id-token: write\n/.test(publish)) problems.push('id-token: write');
  if (!/\n {4}environment: crates-io\n/.test(publish)) problems.push('environment crates-io');
  const tokens = (release.match(/CARGO_REGISTRY_TOKEN/g) || []).length;
  if (tokens !== 1) problems.push('CARGO_REGISTRY_TOKEN count ' + tokens);
  const step = /\n {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/;
  if (!step.test(publish)) problems.push('cargo publish step');
  return problems;
}

test('Given the release workflow, when read, then tag and manual triggers, trusted publishing and pinned actions hold', () => {
  const release = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  assert.match(release, /^name: release$/m);
  const on = release.slice(release.indexOf('\non:'), release.indexOf('\npermissions:'));
  assert.equal(on.trim(), 'on:\n  push:\n    tags: ["v*"]\n  workflow_dispatch:');
  assert.match(release, /^permissions:\n {2}contents: read$/m);
  assert.deepEqual(releaseTokenProblems(release), []);
  const publish = release.slice(release.indexOf('\n  publish-crate:'));
  const check = release.slice(release.indexOf('\n  check:'), release.indexOf('\n  publish-crate:'));
  assert.ok(check.length > 0 && publish.length > 0, 'jobs check and publish-crate must exist');
  assert.match(publish, /\n {4}needs: check\n/);
  assert.match(publish, /\n {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  for (const line of release.split('\n').filter((line) => /^\s*(-\s+)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # \S+/, line);
  }
});

test('Given a stored secret, an id-token in check or no environment, when the release workflow is checked, then it fails', () => {
  const release = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const tokenLine = '          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}';
  const stored = release.replace(tokenLine, '          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notDeepEqual(releaseTokenProblems(stored), []);
  const moved = release.replace('    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch',
    '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch');
  assert.notEqual(moved, release, 'mutation must change the check job');
  assert.notDeepEqual(releaseTokenProblems(moved), []);
  const noEnvironment = release.replace('    environment: crates-io\n', '');
  assert.notDeepEqual(releaseTokenProblems(noEnvironment), []);
});

function runPythonVersion(t, crate, python) {
  const dir = sandbox(t);
  mkdirSync(join(dir, 'python'));
  writeFileSync(join(dir, 'Cargo.toml'), crate);
  if (python !== undefined) writeFileSync(join(dir, 'python/pyproject.toml'), python);
  const label = 'step "Python version: python/pyproject.toml equals Cargo.toml"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate must contain the Python version check');
  const end = gate.indexOf('\nstep ', start + label.length);
  assert.ok(end > start, 'Python version check must precede another step');
  return spawnSync('/bin/bash', ['-c', 'set -euo pipefail\nstep() { :; }\n' + gate.slice(start, end)], {
    cwd: dir, encoding: 'utf8', timeout: 3000,
  });
}

const crateManifest = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const pythonManifest = readFileSync(join(root, 'python/pyproject.toml'), 'utf8');
const versionLine = /^version = "[^"]*"$/m;

test('Given the real manifests, when the Python version is checked, then it passes', (t) => {
  const result = runPythonVersion(t, crateManifest, pythonManifest);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, crate, python] of [
  ['another Python version', crateManifest, pythonManifest.replace(versionLine, 'version = "9.9.9"')],
  ['another crate version', crateManifest.replace(versionLine, 'version = "9.9.9"'), pythonManifest],
  ['no Python version', crateManifest, pythonManifest.replace(versionLine, '')],
  ['no Python manifest', crateManifest, undefined],
]) {
  test(`Given ${name}, when the Python version is checked, then it fails`, (t) => {
    const result = runPythonVersion(t, crate, python);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /Python version:/);
  });
}

// Execute setup with inert installers. No network or system changes are needed.
function runSetup(t, setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8'),
  locks = ['Cargo.lock', 'python/pyo3/Cargo.lock']) {
  const dir = sandbox(t);
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  mkdirSync(join(dir, '.github/workflows'), { recursive: true });
  writeFileSync(join(dir, '.github/workflows/gate-setup.sh'), setup);
  for (const name of ['dirname', 'awk', 'mkdir', 'ln']) symlinkSync(`/usr/bin/${name}`, join(bin, name));
  for (const name of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo', 'cpanm']) {
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\nprintf '%s' '${name}'\nprintf ' <%s>' "$@"\nprintf '\\n'\n`);
    chmodSync(path, 0o755);
  }
  const git = join(bin, 'git');
  writeFileSync(git, `#!/bin/bash\nprintf '%s\\0' ${locks.map((s) => `'${s}'`).join(' ')}\n`);
  chmodSync(git, 0o755);
  const apt = join(bin, 'apt-cache');
  writeFileSync(apt, '#!/bin/bash\necho "cppcheck | 2.13.0-2 | packages"\n');
  chmodSync(apt, 0o755);
  const result = spawnSync('/bin/bash', [join(dir, '.github/workflows/gate-setup.sh')], {
    cwd: dir, env: { HOME: dir, PATH: bin }, encoding: 'utf8', timeout: 3000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

function checkSetup(output, script = gate) {
  // Shell, C/C++, binutils, Git, Python, Perl and core utilities come with ubuntu-24.04.
  // venv/dev and libffi-dev supply the Python and Perl build prerequisites.
  const commands = {
    'clang-tidy': /sudo <apt-get> <install>[^\n]*<clang-tidy-18>/,
    cppcheck: /sudo <apt-get> <install>[^\n]*<cppcheck=2\.13\.0-[^>]+>/,
    'python3-dev': /sudo <apt-get> <install>[^\n]*<python3-dev>/,
    'python3-venv': /sudo <apt-get> <install>[^\n]*<python3-venv>/,
    'libffi-dev': /sudo <apt-get> <install>[^\n]*<libffi-dev>/,
    'pkg-config': /sudo <apt-get> <install>[^\n]*<pkg-config>/,
    'x86_64-w64-mingw32-gcc': /sudo <apt-get> <install>[^\n]*<gcc-mingw-w64-x86-64>/,
    wine: /sudo <apt-get> <install>[^\n]*<wine>/,
    'aarch64-linux-gnu-gcc': /sudo <apt-get> <install>[^\n]*<gcc-aarch64-linux-gnu>/,
    'qemu-aarch64': /sudo <apt-get> <install>[^\n]*<qemu-user>/,
    cpanm: /sudo <apt-get> <install>[^\n]*<cpanminus>/,
    tsc: /sudo <npm> <install> <--global> <typescript@5\.9\.3>/,
    ruff: /python3 <-m> <pip> <install>[^\n]*<ruff==0\.17\.6>/,
    maturin: /python3 <-m> <pip> <install>[^\n]*<maturin==1\.16\.0>/,
    pytest: /python3 <-m> <pip> <install>[^\n]*<pytest==9\.0\.2>/,
    gofumpt: /go <install> <mvdan\.cc\/gofumpt@v0\.8\.0>/,
    goimports: /go <install> <golang\.org\/x\/tools\/cmd\/goimports@v0\.31\.0>/,
    staticcheck: /go <install> <honnef\.co\/go\/tools\/cmd\/staticcheck@v0\.8\.2>/,
    'golangci-lint': /go <install> <github\.com\/golangci\/golangci-lint\/v2\/cmd\/golangci-lint@v2\.15\.0>/,
    'FFI::Platypus': /cpanm [^\n]*<FFI::Platypus@2\.12>/,
    'Test2::V0': /cpanm [^\n]*<Test2::Suite@0\.000162>/,
    perlcritic: /cpanm [^\n]*<Perl::Critic@1\.156>/,
    perltidy: /cpanm [^\n]*<Perl::Tidy@20260826>/,
  };
  for (const [tool, pattern] of Object.entries(commands)) assert.match(output, pattern, tool);
  // TypeScript also uses --target; only Rust commands name installable targets.
  for (const match of script.matchAll(/^(?:require_target |cargo (?:build|rustc)\b[^\n]*?--target )(\S+)/gm)) {
    assert.ok(output.includes(`<${match[1]}>`), match[1]);
  }
  const imageTools = ['c++', 'cargo', 'cc', 'g++', 'gcc', 'go', 'nm', 'node', 'rustup'];
  const declared = gate.match(/for tool in ([^;]+); do/);
  assert.ok(declared, 'gate prerequisite list');
  for (const tool of declared[1].split(' ')) {
    assert.ok(imageTools.includes(tool) || Object.hasOwn(commands, tool), `setup coverage: ${tool}`);
  }
  for (const match of gate.matchAll(/python3 -c 'import (\w+)'/g)) {
    assert.ok(Object.hasOwn(commands, match[1]), `Python module ${match[1]}`);
  }
  for (const module of gate.match(/for module in ([^;]+); do/)[1].split(' ')) {
    assert.ok(Object.hasOwn(commands, module.split('=')[0]), `Perl module ${module}`);
  }
  return Object.keys(commands);
}

test('Given every gate prerequisite, when setup runs, then pinned installers cover each requirement', (t) => {
  checkSetup(runSetup(t));
});

test('Given a TypeScript target, when setup coverage is checked, then only Rust targets require installation', (t) => {
  checkSetup(runSetup(t), gate + '\ntsc --target ES2030 excel/src/functions.ts\n');
});

for (const command of ['build', 'rustc']) {
  test(`Given an uninstalled cargo ${command} target, when setup coverage is checked, then it names the target`, (t) => {
    const script = gate + `\ncargo ${command} --locked --target missing-rust-target\n`;
    assert.throws(() => checkSetup(runSetup(t), script), /missing-rust-target/);
  });
}

test('Given each removed installer, when setup coverage is checked, then it fails and names the tool', (t) => {
  const output = runSetup(t);
  for (const tool of checkSetup(output)) {
    const token = { tsc: 'typescript@', cpanm: '<cpanminus>',
      'x86_64-w64-mingw32-gcc': '<gcc-mingw-w64-x86-64>',
      'aarch64-linux-gnu-gcc': '<gcc-aarch64-linux-gnu>', 'qemu-aarch64': '<qemu-user>',
      perlcritic: 'Perl::Critic@', perltidy: 'Perl::Tidy@',
      'Test2::V0': 'Test2::Suite@' }[tool] ?? tool;
    const removed = output.replaceAll(token, 'REMOVED');
    assert.throws(() => checkSetup(removed), (error) => error.message.includes(tool), tool);
  }
});

test('Given all repository lockfiles, when setup runs, then every manifest is fetched with --locked', (t) => {
  const listed = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'], {
    cwd: root, encoding: 'utf8', timeout: 3000,
  });
  assert.ifError(listed.error);
  assert.equal(listed.status, 0, listed.stderr);
  const locks = listed.stdout.split('\0').filter(Boolean);
  assert.ok(locks.includes('python/pyo3/Cargo.lock'));
  locks.push('extra package/Cargo.lock');
  const output = runSetup(t, undefined, locks);
  const fetches = output.split('\n').filter((line) => line.startsWith('cargo '));
  assert.deepEqual(fetches, locks.map((lock) =>
    `cargo <fetch> <--locked> <--manifest-path> <${lock.replace(/Cargo\.lock$/, 'Cargo.toml')}>`));
});

test('Given maturin removed from setup, when coverage is checked, then it fails and names maturin', (t) => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const output = runSetup(t, setup.replace('maturin==1.16.0', ''));
  assert.throws(() => checkSetup(output), /maturin/);
});

for (const target of ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu']) {
  test(`Given ${target} removed from setup, when coverage is checked, then it fails and names the target`, (t) => {
    const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
    assert.throws(() => checkSetup(runSetup(t, setup.replace(target, ''))),
      (error) => error.message.includes(target));
  });
}

test('Given the pyo3 build, when the wheel is built, then it reuses the target directory with two jobs', () => {
  assert.match(gate, /cargo build[^\n]*--manifest-path python\/pyo3\/Cargo\.toml --target-dir target\/pyo3/);
  assert.match(gate, /maturin build --release --locked --offline \$J --target-dir \.\.\/target\/pyo3 -o \.\.\/target\/wheels/);
});

test('Given the Windows target is absent, when the gate runs, then it fails before cargo', (t) => {
  assertFailure(runPrerequisites(t, { targets: target }),
    'required Rust target x86_64-pc-windows-gnu is not installed (rustup target add x86_64-pc-windows-gnu)');
});
