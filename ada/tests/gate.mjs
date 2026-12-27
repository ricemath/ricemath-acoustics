// Given/When/Then checks of optional Ada gate tools, without a compiler dependency.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const script = readFileSync(new URL('../gate.sh', import.meta.url), 'utf8');
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove'];

function run({ installed = [], failing = '', aunit = true, output = '' } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'acoustics-ada-'));
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  mkdirSync(join(dir, 'ada'));
  for (const name of installed) {
    const path = join(bin, name);
    const report = name === 'gnatcheck' && failing === name
      ? `while [ $# -gt 0 ]; do if [ "$1" = -o ]; then printf '%s\\n' 'src/x.adb:7:3: goto statement' > "$2"; fi; shift; done\n`
      : '';
    writeFileSync(path, `#!/bin/bash\n${report}printf '%s\\n' '${name} ran'\nexit ${name === failing ? 1 : 0}\n`);
    chmodSync(path, 0o755);
  }
  if (installed.includes('gprbuild')) {
    const path = join(bin, 'gprls');
    writeFileSync(path, `#!/bin/bash\nexit ${aunit ? 0 : 1}\n`);
    chmodSync(path, 0o755);
    mkdirSync(join(dir, 'target/ada/tests'), { recursive: true });
    const runner = join(dir, 'target/ada/tests/run_tests');
    writeFileSync(runner, `#!/bin/bash\nprintf '%s\\n' '${output}'\nexit ${failing === 'aunit' ? 1 : 0}\n`);
    chmodSync(runner, 0o755);
  }
  return spawnSync('/bin/bash', ['-c', script + '\nprintf "GATE GREEN\\n"\n'], {
    cwd: dir, env: { PATH: bin, PWD: dir }, encoding: 'utf8', timeout: 3000,
  });
}

test('Given no Ada tools, when the Ada gate runs, then every step skips and ends green', () => {
  const result = run();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm)?.length, 5);
  assert.match(result.stdout, /GATE GREEN\n$/);
});

test('Given no gprbuild but other Ada tools, when the Ada gate runs, then every step skips', () => {
  const result = run({ installed: tools.filter((name) => name !== 'gprbuild') });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm)?.length, 5);
  assert.doesNotMatch(result.stdout, / ran/);
  assert.match(result.stdout, /GATE GREEN\n$/);
});

test('Given all Ada tools, when the Ada gate runs, then every tool and AUnit run', () => {
  const result = run({ installed: tools, output: 'AUnit passed' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  for (const tool of tools) assert.ok(result.stdout.includes(`${tool} ran`));
  assert.match(result.stdout, /AUnit passed/);
  assert.doesNotMatch(result.stdout, /SKIPPED:/);
});

for (const failing of [...tools, 'aunit']) {
  test(`Given failing ${failing}, when the Ada gate runs, then it stops`, () => {
    const result = run({ installed: tools, failing });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

test('Given AUnit absent, when the Ada gate runs, then it fails and names AUnit', () => {
  const result = run({ installed: tools, aunit: false });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout + result.stderr, /AUnit/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});

test('Given gnatcheck exit 1 with a report, when the Ada gate runs, then it stops and prints the finding', () => {
  const result = run({ installed: tools, failing: 'gnatcheck' });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /src\/x\.adb:7:3: goto statement/);
  assert.doesNotMatch(result.stdout, /gnatprove ran|GATE GREEN/);
});
