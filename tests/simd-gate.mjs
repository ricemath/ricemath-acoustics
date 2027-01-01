// ARM64 gate prerequisites must fail explicitly before any build starts.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const arm64TestCommands = gate
  .split('\n')
  .filter((line) => line.includes('cargo test') && line.includes('--target aarch64-unknown-linux-gnu'));
const prefix = gate.slice(0, gate.indexOf('step "gate prerequisite regression tests"'));
const targets = ['thumbv7em-none-eabihf', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
const checkList = gate.match(/^check_tools ([\s\S]*?) \|\| exit 1$/m)[1].replace(/\\\n/g, ' ').split(/\s+/).filter(Boolean);
const tools = [...checkList.filter((item) => !item.includes(':')), 'python3', 'perl'];

function run(t, { missing, armTarget = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'acoustics-neon-gate-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  mkdirSync(join(dir, 'tools'));
  writeFileSync(join(dir, 'tools/gate_tools.sh'), readFileSync(join(root, 'tools/gate_tools.sh')));
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const tool of new Set(tools)) {
    if (tool === missing) continue;
    let body = 'exit 0';
    if (tool === 'rustup') {
      const installed = targets.filter((target) => armTarget || target !== 'aarch64-unknown-linux-gnu');
      body = `printf '%s\\n' ${installed.map((target) => `'${target}'`).join(' ')}`;
    }
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  const script = join(dir, 'tools/gate.sh');
  writeFileSync(script, `${prefix}\nprintf 'PREREQUISITES READY\\n'\n`);
  const result = spawnSync('/bin/bash', [script], {
    env: { HOME: dir, PATH: bin }, encoding: 'utf8', timeout: 1000,
  });
  assert.ifError(result.error);
  return result;
}

for (const tool of ['qemu-aarch64', 'aarch64-linux-gnu-gcc']) {
  test(`Given missing ${tool}, when prerequisites run, then the gate fails with its name`, (t) => {
    const result = run(t, { missing: tool });
    assert.equal(result.status, 1);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|PREREQUISITES READY|GATE GREEN/);
  });
}

test('Given a missing ARM64 target, when prerequisites run, then the gate fails with its name', (t) => {
  const result = run(t, { armTarget: false });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: aarch64-unknown-linux-gnu/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|PREREQUISITES READY|GATE GREEN/);
});

test('Given ARM64 tools and target, when prerequisites run, then checks pass', (t) => {
  const result = run(t);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /PREREQUISITES READY/);
});

test('Given the gate, when ARM64 tests run, then optimized debug builds run the same tests', () => {
  const originalCommands = [
    'cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch',
    'cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch',
  ];
  assert.equal(arm64TestCommands.length, originalCommands.length);
  arm64TestCommands.forEach((command, index) => {
    assert.match(command, /^CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_TEST_OPT_LEVEL=2 cargo test /);
    assert.equal(command.replace(/^CARGO_PROFILE_DEV_OPT_LEVEL=2 CARGO_PROFILE_TEST_OPT_LEVEL=2 /, ''), originalCommands[index]);
    assert.doesNotMatch(command, /(?:^|\s)--release(?:\s|$)/);
  });
  assert.match(gate, /printf '\\nGATE GREEN\\n'\s*$/);
});
