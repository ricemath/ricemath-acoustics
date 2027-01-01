// Calls every function of the C header from COBOL and from C with the same inputs.
// COBOL results must equal the C results bit for bit, and fixture rows must agree with
// the repository fixtures. Run from the repository root after the C library is built:
//   node cobol/test/replay.mjs
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const out = join(root, 'target/cobol');
mkdirSync(out, { recursive: true });
const header = readFileSync(join(root, 'capi/include/ricemath_acoustics.h'), 'utf8');
// docs/withdrawn.txt closes these functions: no row and no default call of them is replayed.
const closed = new Set(readFileSync(join(root, 'docs/withdrawn.txt'), 'utf8').split('\n')
  .filter((line) => line.trim() && !line.startsWith('#')).map((line) => line.split('\t')[0]));
const failures = [];
const fail = (message) => failures.push(message);

// ---- the header ----
const constants = readFileSync(join(root, 'cobol/copy/ricemath-constants.cpy'), 'utf8');
for (const [, name, value] of header.matchAll(/^#define (RM_ACOUSTICS_\w+) (\d+)$/gm)) {
  const line = new RegExp(`78 +${name.replaceAll('_', '-')} VALUE ${value}\\.`);
  if (!line.test(constants)) fail(`ricemath-constants.cpy: ${name} is missing or differs`);
}

const SIZE = { double: 8, float: 4, size_t: 8, int32_t: 4, uint32_t: 4,
  rm_acoustics_band: 24, rm_acoustics_band_f32: 12,
  rm_acoustics_level_at_distance: 40, rm_acoustics_level_at_distance_f32: 32 };
const excluded = new Set(readFileSync(join(root, 'docs/language-coverage.md'), 'utf8').split('\n')
  .filter((line) => line.startsWith('| cobol | '))
  .map((line) => `rm_acoustics_${line.split('|')[2].trim()}`));
const functions = [...header.matchAll(/^int32_t (rm_acoustics_\w+)\((.*rm_acoustics_error_detail \*detail)\);$/gm)]
  .filter(([, name]) => !excluded.has(name))
  .map(([, name, list]) => {
    const params = list.split(', ').slice(0, -1).map((text) => {
      const [, isConst, type, star, id] = text.match(/^(const )?(\w+) (\*)?(\w+)$/);
      let kind = 'scalar';
      if (star) kind = isConst ? 'in' : ['levels', 'state'].includes(id) ? 'io' : 'out';
      return { type, id, kind };
    });
    for (const p of params.filter((q) => q.kind !== 'scalar')) {
      p.row = p.id === 'sos' ? 6 : p.id === 'state' ? 2 : 1;
      p.len = params.findIndex((q) => q.id === `${p.id}_len`);
    }
    return { name, base: name.slice(13).replace(/_f32$/, ''), f32: name.endsWith('_f32'), params };
  });
const declared = header.match(/^int32_t rm_acoustics_\w+\(.*rm_acoustics_error_detail/gm).length;
const excused = [...excluded].filter((name) => header.includes(`${name}(`)).length;
if (functions.length + excused !== declared) fail(`parsed ${functions.length} of ${declared} functions`);

// ---- the cases ----
const signal = (ma, mb, w, n) =>
  Array.from({ length: n }, (_, i) => Math.sqrt(10 ** (-6 * i / ma) + w * 10 ** (-6 * i / mb)));
const DEFAULTS = {
  temperature: 293.15, pressure: 101325, vapour_fraction: 0.01, fraction: 3, index: 0, order: 3,
  sample_rate: 48000, weighting: 0, range: 1, frequency: 500, speed: 343, volume: 60, area: 94,
  edge_length: 48, surface_area: 94, mean_coefficient: 0.2, reverberation_time: 0.8,
  attenuation: 0, absorption_area: 20, directivity: 2, room_constant: 25, distance: 3,
  power_level: 90, first_index: -3, reference_duration: 8, criterion_level: 90,
  criterion_duration: 8, exchange_rate: 5, threshold: 80, level: 95, dose: 150,
  time_constant: 0.125, reference: 0.00002, reference_distance: 1,
  calibration: 1, calibration_u: 0.01, known_rms: 0.1, count: 48000, frames: 48000, channel_count: 1, window: 4,
  layout: 0, power: 0.01, power_u: 0.001,
  samples: signal(4800, 4800, 0.1, 48000).map((v) => 0.1 * Math.sin(v * 300)), energy: [0.1, 0.2, 0.3],
  segments: Array.from({ length: 40 }, (_, i) => 0.01 + 0.0001 * i), weights: [1],
  levels: [80, 85, 90], band_levels: [80, 85, 90], durations: [2, 2, 1], areas: [10, 20, 30],
  coefficients: [0.1, 0.2, 0.3], lengths: [5, 4, 3], orders: [1, 0, 0],
  pressures: [0.1, -0.2, 0.3, 0.05], input: [1, 0.5, -0.25], state: [0, 0],
  sos: [1, 0, 0, 1, 0, 0], impulse: signal(200, 400, 0.1, 400),
  total: 90, background: 80, surface_mass: 10, impedance: 413, limit_angle: 1.36, thickness: 0.01,
  young_modulus: 7e10, density: 2500, poisson_ratio: 0.22, leq: 80, duration: 100, percent: 10,
  ratio: 2, start_db: -5, end_db: -25, early_time: 0.002,
};
const CAPACITY = { sos_len: 8, segments_len: 16, weights_len: 8, energy_len: 8 };

// values: one entry per parameter (number, array, or undefined for output buffers).
function complete(f, values) {
  f.params.forEach((p) => {
    if (p.kind === 'scalar' || p.len < 0) return;
    const given = values[f.params.indexOf(p)];
    if (given) values[p.len] = given.length / p.row;
    else if (p.id === 'out') {
      const source = f.params.findIndex((q) => q.kind === 'in' && q.id !== 'sos');
      values[p.len] = source >= 0 ? values[source].length : 12;
    }
    else if (p.id === 'scratch') values[p.len] = values[f.params.findIndex((q) => q.id === 'impulse')].length;
    else values[p.len] = CAPACITY[`${p.id}_len`];
  });
  return values;
}
// Row counts of the recording functions: one band of three rows, or two rows for the accumulator.
const SHAPES = {
  recording_band_levels: { fraction: 1, first_index: 0, order: 3, sos_len: 3, state_len: 3, out_len: 1 },
  recording_total_level: { sos_len: 3, state_len: 3 },
  recording_level_series: { sos_len: 3, state_len: 3 },
  band_bank_accumulate: { order: 2, sos: Array(2).fill([1, 0, 0, 1, 0, 0]).flat(), state_len: 2, energy_len: 1 },
};
const defaults = (f) => {
  const shape = SHAPES[f.base] ?? {};
  const values = complete(f, f.params.map((p) => {
    if (p.id.endsWith('_len') || (p.kind !== 'scalar' && !['in', 'io'].includes(p.kind))) return undefined;
    if (p.id in shape && !p.id.endsWith('_len')) return structuredClone(shape[p.id]);
    if (p.id === 'state' && 'state_len' in shape) return Array(shape.state_len * 2).fill(0);
    return structuredClone(DEFAULTS[p.id]);
  }));
  f.params.forEach((p, i) => { if (p.id.endsWith('_len') && p.id in shape) values[i] = shape[p.id]; });
  return values;
};
// An input that the library must reject.
function rejected(f) {
  const values = defaults(f);
  const at = f.params.findIndex((p) => ['fraction', 'layout'].includes(p.id));
  if (at >= 0) values[at] = f.params[at].id === 'layout' ? 99 : 0;
  else {
    const i = f.params.findIndex((p) => ['double', 'float'].includes(p.type) && ['scalar', 'in', 'io'].includes(p.kind));
    if (Array.isArray(values[i])) values[i][0] = NaN;
    else values[i] = NaN;
  }
  return values;
}

const RANGES = { EarlyDecay: 0, T20: 1, T30: 2, A: 0, C: 1, Z: 2 };
function fixtureCase(f, variant, args) {
  const values = new Array(f.params.length);
  const numbers = args.split(';').map(Number);
  let h;
  let sample;
  if (f.params.some((p) => p.id === 'impulse')) {
    h = signal(...numbers.splice(0, 4));
    if (f.f32) h = h.map(Math.fround);
    if (f.base === 'schroeder_decay') sample = numbers.pop();
  }
  const isLength = (p) => p.id.endsWith('_len');
  const fromVariant = (p) => ['weighting', 'range'].includes(p.id);
  const scalars = f.params.filter((p) => p.kind === 'scalar' && !isLength(p) && !fromVariant(p)).length;
  const arrays = f.params.filter((p) => ['in', 'io'].includes(p.kind) && p.id !== 'impulse').length;
  const each = arrays ? (numbers.length - scalars) / arrays : 0;
  let next = 0;
  f.params.forEach((p, i) => {
    if (p.id === 'impulse') values[i] = h;
    else if (['in', 'io'].includes(p.kind)) values[i] = numbers.slice(next, (next += each));
    else if (p.kind === 'scalar' && fromVariant(p)) values[i] = RANGES[variant];
    else if (p.kind === 'scalar' && !isLength(p)) values[i] = numbers[next++];
  });
  return { values: complete(f, values), sample };
}

const cases = [];
for (const [file, f32, eps] of [['values.tsv', false, 2 ** -52], ['values_f32.tsv', true, 2 ** -23]]) {
  for (const line of readFileSync(join(root, 'tests/fixtures', file), 'utf8').split('\n')) {
    if (!line || line.startsWith('#') || line.startsWith('function\t')) continue;
    const [base, variant, args, error, o, , scale, k] = line.split('\t');
    if (closed.has(base)) continue;
    const id = functions.findIndex((f) => f.base === base && f.f32 === f32);
    if (id < 0) { fail(`${file}: no function ${base}`); continue; }
    cases.push({ id, ...fixtureCase(functions[id], variant, args),
      row: { label: `${file} ${base} ${variant} ${args}`, variant, error, o: Number(o), tolerance: Number(k) * eps * Number(scale) } });
  }
}
// ---- the data files of tests/data: the functions that values.tsv does not hold ----
const num = (text) => (text === 'inf' ? Infinity : text === '-inf' ? -Infinity : Number(text));
const IDENTITY_SECTION = [1, 0, 0, 1, 0, 0];
const DATA_FILES = {
  time_weighting: ['exponential_mean_squares', 'max_time_weighted_level', 'peak_level'],
  noise_dose: ['daily_exposure_level', 'noise_dose'],
  weighted_bands: ['weighted_band_levels', 'weighted_total_level'],
  weighting_filters: ['weighting_filter', 'sos_response_db'],
  band_filters: ['band_filter'],
  room_modes: ['rectangular_mode_frequency', 'fitzroy_reverberation_time'],
};
// Returns null for a row that needs a table from another call (sos_filter, sos_response_db values).
function dataCase(file, f, variant, args, error) {
  const given = {};
  const lens = {};
  let sample = 0;
  let pick = 'out';
  const fields = args.split(';');
  if (file === 'time_weighting') {
    const [rate, constant, reference, n, start, end, ...block] = fields.map(num);
    Object.assign(given, { sample_rate: rate, time_constant: constant, reference,
      pressures: Array.from({ length: n }, (_, i) => (i >= start && i < end ? block[i % block.length] : 0)) });
    if (f.base === 'exponential_mean_squares') {
      if (error.endsWith(':out')) lens.out = Number(variant); else sample = Number(variant);
    }
  } else if (file === 'noise_dose') {
    f.params.filter((p) => p.id !== 'out' && !p.id.endsWith('_len')).forEach((p, i) => {
      given[p.id] = p.kind === 'scalar' ? num(fields[i]) : fields[i] === '_' ? [] : fields[i].split(',').map(num);
    });
  } else if (file === 'weighted_bands') {
    const [fraction, firstIndex, , ...levels] = fields.map(num);
    Object.assign(given, { weighting: RANGES[variant], fraction, first_index: firstIndex, band_levels: levels });
  } else if (file === 'weighting_filters') {
    const [rate, a, b, capacity] = fields.map(num);
    if (f.base === 'weighting_filter') {
      Object.assign(given, { weighting: RANGES[variant], sample_rate: rate });
      lens.sos = capacity;
      pick = 'sos';
      sample = a * 6 + b;
    } else {
      if (error === '-' || variant === 'zero') return null;
      Object.assign(given, { frequency: a, sample_rate: rate, sos: Array(capacity).fill(IDENTITY_SECTION).flat() });
    }
  } else if (file === 'band_filters') {
    if (error === '-') return null;
    const [fraction, index, order, rate, , capacity] = fields.map(num);
    Object.assign(given, { fraction, index, order, sample_rate: rate });
    lens.sos = capacity;
    pick = 'sos';
  } else {
    const numbers = fields.map(num);
    const scalars = f.params.filter((p) => p.kind === 'scalar' && !p.id.endsWith('_len')).length;
    const arrays = f.params.filter((p) => p.kind === 'in').length;
    const each = (numbers.length - scalars) / arrays;
    let next = 0;
    f.params.forEach((p) => {
      if (p.kind === 'in') given[p.id] = numbers.slice(next, (next += each));
      else if (p.kind === 'scalar' && !p.id.endsWith('_len')) given[p.id] = numbers[next++];
    });
  }
  const values = new Array(f.params.length);
  f.params.forEach((p, i) => { if (p.id in given) values[i] = given[p.id]; });
  complete(f, values);
  for (const [id, length] of Object.entries(lens)) values[f.params.find((p) => p.id === id).len] = length;
  return { values, sample, pick };
}
let dataRows = 0;
for (const [file, names] of Object.entries(DATA_FILES)) {
  for (const [suffix, f32, eps] of [['', false, 2 ** -52], ['_f32', true, 2 ** -23]]) {
    for (const line of readFileSync(join(root, 'tests/data', `${file === 'band_filters' ? file : file + suffix}.tsv`), 'utf8').split('\n')) {
      if (!line || line.startsWith('#') || line.startsWith('function\t')) continue;
      const cells = file === 'room_modes'
        ? line.split('\t').slice(1).map((cell) => [line.split('\t')[0], ...cell.split('|')])
        : [line.split('\t').flatMap((c, i) => (i === 5 ? [c, c] : [c]))];
      for (const [base, variant, args, error, o, , scale, k] of cells) {
        if (!names.includes(base) || closed.has(base)) continue;
        const id = functions.findIndex((f) => f.base === base && f.f32 === f32);
        if (id < 0) { fail(`${file}${suffix}: no function ${base}`); continue; }
        const made = dataCase(file, functions[id], variant, args, error);
        if (!made) continue;
        dataRows += 1;
        cases.push({ id, ...made, row: { label: `${file}${suffix} ${base} ${variant} ${args.slice(0, 80)}`, variant, error,
          o: Number(o), tolerance: Number(k) * eps * Number(scale) } });
      }
    }
  }
}
functions.forEach((f, id) => {
  if (closed.has(f.base)) return;
  cases.push({ id, values: defaults(f), accept: true });
  cases.push({ id, values: rejected(f), reject: true });
});

// ---- the input file ----
function bytes(type, value) {
  const b = Buffer.alloc(SIZE[type]);
  if (type === 'double') b.writeDoubleLE(value);
  else if (type === 'float') b.writeFloatLE(value);
  else if (type === 'size_t') b.writeBigUInt64LE(BigInt(value));
  else if (type === 'int32_t') b.writeInt32LE(value);
  else b.writeUInt32LE(value);
  return b;
}
const slot = (b) => Buffer.concat([b, Buffer.alloc(8 - b.length)]);
const int = (value) => slot(bytes('int32_t', value));
writeFileSync(join(out, 'cases.bin'), Buffer.concat(cases.flatMap((c) => {
  const parts = [int(c.id + 1)];
  // All scalars first (in parameter order), then the input arrays.
  const { params } = functions[c.id];
  params.forEach((p, i) => {
    if (p.kind === 'scalar') parts.push(slot(bytes(p.type, c.values[i])));
  });
  params.forEach((p, i) => {
    if (p.kind !== 'scalar' && p.kind !== 'out') {
      parts.push(int(c.values[i].length * SIZE[p.type]), ...c.values[i].map((v) => bytes(p.type, v)));
    }
  });
  return parts;
})));
// Byte count of a buffer that the call may write (0: not written back).
const written = (p) => p.kind === 'out' || p.kind === 'io';

// ---- the two programs ----
const VIEW = { double: 'D', float: 'F', size_t: 'U', uint32_t: 'W', int32_t: 'I' };
const C_NAMES = ['version', 'error_kind', 'error_kind_name'];
function cobolCase(f, id) {
  const lines = [`    WHEN ${id + 1}`];
  const using = [];
  let slots = 0;
  let buffers = 0;
  const after = [];
  f.params.forEach((p) => {
    if (p.kind === 'scalar') {
      p.slot = ++slots;
      lines.push(`      MOVE 8 TO N-BYTES  PERFORM READ-BYTES  MOVE IN-BUF(1:8) TO SL-${slots}`);
    }
  });
  f.params.forEach((p) => {
    if (p.kind === 'scalar') using.push(`BY VALUE SL-${p.slot}-${VIEW[p.type]}`);
  });
  let at = 0;
  const refs = f.params.map((p) => {
    if (p.kind === 'scalar') return using[at++];
    const count = p.len < 0 ? `${SIZE[p.type]}`
      : `SL-${f.params[p.len].slot}-U * ${p.row * SIZE[p.type]}`;
    let buffer;
    if (p.kind === 'out' || p.id === 'scratch') {
      buffer = p.id === 'scratch' ? 'SCRATCH-BUF' : p.id === 'out' ? 'OUT-BUF' : 'TABLE-BUF';
      lines.push(`      COMPUTE N-BYTES = ${count}`, `      MOVE ALL X"00" TO ${buffer}(1:N-BYTES)`);
    } else {
      buffer = `BUF-${++buffers}`;
      lines.push(`      PERFORM READ-ARRAY  MOVE IN-BUF TO ${buffer}`);
    }
    if (written(p)) after.push(`      COMPUTE N-BYTES = ${count}`, `      MOVE ${buffer} TO IN-BUF  PERFORM WRITE-BYTES`);
    return `BY REFERENCE ${buffer}`;
  });
  lines.push(`      CALL "${f.name}" USING`, ...refs.map((r) => `        ${r}`),
    '        BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL', '        RETURNING STATUS-CODE', '      END-CALL',
    '      PERFORM WRITE-STATUS', ...after);
  return lines.join('\n');
}
// One slot more than any function needs: READ-ARRAY and WRITE-STATUS use the last one as scratch.
const slots = 1 + Math.max(...functions.map((f) => f.params.filter((p) => p.kind === 'scalar').length));
const range = (n) => Array.from({ length: n }, (_, i) => i + 1);
const cobol = `IDENTIFICATION DIVISION.
PROGRAM-ID. calls.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-constants.cpy".
COPY "ricemath-types.cpy".
${range(slots).map((i) => [`01 SL-${i} PIC X(8).`,
  ...[['D', 'COMP-2'], ['F', 'COMP-1'], ['U', 'BINARY-DOUBLE UNSIGNED'], ['W', 'BINARY-LONG UNSIGNED'], ['I', 'BINARY-LONG SIGNED']]
    .map(([v, t]) => `01 SL-${i}-${v} REDEFINES SL-${i} ${t}.`)].join('\n')).join('\n')}
01 IN-BUF PIC X(1200000).
01 BUF-1 PIC X(1200000).
01 BUF-2 PIC X(1200000).
01 BUF-3 PIC X(1200000).
01 OUT-BUF PIC X(1200000).
01 TABLE-BUF PIC X(1200000).
01 SCRATCH-BUF PIC X(1200000).
01 IN-NAME PIC X(16) VALUE "cases.bin".
01 OUT-NAME PIC X(16) VALUE "cobol.bin".
01 IN-HANDLE PIC X(4).
01 OUT-HANDLE PIC X(4).
01 IN-AT PIC X(8) COMP-X VALUE 0.
01 OUT-AT PIC X(8) COMP-X VALUE 0.
01 IO-COUNT PIC X(4) COMP-X.
01 ACCESS-READ PIC X COMP-X VALUE 1.
01 ACCESS-WRITE PIC X COMP-X VALUE 2.
01 NONE-FLAG PIC X COMP-X VALUE 0.
01 N-BYTES BINARY-LONG UNSIGNED.
01 FUNC-NO BINARY-LONG SIGNED.
01 STATUS-CODE BINARY-LONG SIGNED.
01 AT-END-FLAG PIC X VALUE "N".
01 SHOWN PIC -(9)9.
01 ARG-CODE BINARY-LONG SIGNED.
01 TEXT-AT USAGE POINTER.
01 C-TEXT PIC X(64) BASED.
01 TEXT-OUT PIC X(64).
PROCEDURE DIVISION.
  CALL "CBL_OPEN_FILE" USING IN-NAME ACCESS-READ NONE-FLAG NONE-FLAG IN-HANDLE
  IF RETURN-CODE NOT = 0 DISPLAY "cannot open cases.bin" STOP RUN RETURNING 1 END-IF
  CALL "CBL_CREATE_FILE" USING OUT-NAME ACCESS-WRITE NONE-FLAG NONE-FLAG OUT-HANDLE
  IF RETURN-CODE NOT = 0 DISPLAY "cannot create cobol.bin" STOP RUN RETURNING 1 END-IF
  PERFORM UNTIL AT-END-FLAG = "Y"
    MOVE 8 TO IO-COUNT
    CALL "CBL_READ_FILE" USING IN-HANDLE IN-AT IO-COUNT NONE-FLAG IN-BUF
    IF RETURN-CODE NOT = 0
      MOVE "Y" TO AT-END-FLAG
    ELSE
      ADD 8 TO IN-AT
      MOVE IN-BUF(1:8) TO SL-1
      MOVE SL-1-I TO FUNC-NO
      PERFORM ONE-CASE
    END-IF
  END-PERFORM
  CALL "CBL_CLOSE_FILE" USING OUT-HANDLE
  CALL "rm_acoustics_version" RETURNING TEXT-AT
  PERFORM SHOW-TEXT
  PERFORM VARYING ARG-CODE FROM 0 BY 1 UNTIL ARG-CODE > 6
    CALL "rm_acoustics_error_kind" USING BY VALUE ARG-CODE RETURNING STATUS-CODE
    MOVE STATUS-CODE TO SHOWN
    DISPLAY FUNCTION TRIM(SHOWN)
    CALL "rm_acoustics_error_kind_name" USING BY VALUE ARG-CODE RETURNING TEXT-AT
    PERFORM SHOW-TEXT
  END-PERFORM
  MOVE 0 TO RETURN-CODE
  STOP RUN.
ONE-CASE.
  EVALUATE FUNC-NO
${functions.map(cobolCase).join('\n')}
    WHEN OTHER
      DISPLAY "unknown function id" STOP RUN RETURNING 1
  END-EVALUATE.
READ-BYTES.
  MOVE N-BYTES TO IO-COUNT
  CALL "CBL_READ_FILE" USING IN-HANDLE IN-AT IO-COUNT NONE-FLAG IN-BUF
  ADD N-BYTES TO IN-AT.
READ-ARRAY.
  MOVE 8 TO N-BYTES
  PERFORM READ-BYTES
  MOVE IN-BUF(1:4) TO SL-${slots}
  MOVE SL-${slots}-W TO N-BYTES
  MOVE ALL X"00" TO IN-BUF
  IF N-BYTES > 0 PERFORM READ-BYTES END-IF.
WRITE-BYTES.
  MOVE N-BYTES TO IO-COUNT
  IF N-BYTES > 0
    CALL "CBL_WRITE_FILE" USING OUT-HANDLE OUT-AT IO-COUNT NONE-FLAG IN-BUF
    ADD N-BYTES TO OUT-AT
  END-IF.
WRITE-STATUS.
  MOVE ALL X"00" TO IN-BUF(1:8)
  MOVE STATUS-CODE TO SL-${slots}-I
  MOVE SL-${slots}(1:4) TO IN-BUF(1:4)
  MOVE 8 TO N-BYTES
  PERFORM WRITE-BYTES
  MOVE RM-ACOUSTICS-ERROR-DETAIL TO IN-BUF
  MOVE FUNCTION LENGTH(RM-ACOUSTICS-ERROR-DETAIL) TO N-BYTES
  PERFORM WRITE-BYTES.
SHOW-TEXT.
  SET ADDRESS OF C-TEXT TO TEXT-AT
  MOVE SPACES TO TEXT-OUT
  UNSTRING C-TEXT DELIMITED BY X"00" INTO TEXT-OUT
  DISPLAY FUNCTION TRIM(TEXT-OUT).
`;

const C_VIEW = { double: 'd', float: 'f', size_t: 'u', uint32_t: 'w', int32_t: 'i' };
function cCase(f, id) {
  const lines = [`    case ${id + 1}: {`];
  let n = 0;
  let buffers = 0;
  const after = [];
  const at = [];
  f.params.forEach((p, i) => {
    if (p.kind === 'scalar') { at[i] = n; lines.push(`      get(&s[${n++}], 8);`); }
  });
  const args = f.params.map((p, i) => {
    if (p.kind === 'scalar') return `s[${at[i]}].${C_VIEW[p.type]}`;
    const count = p.len < 0 ? `${SIZE[p.type]}` : `(size_t)s[${at[p.len]}].u * ${p.row * SIZE[p.type]}`;
    let buffer;
    if (p.kind === 'out' || p.id === 'scratch') {
      buffer = p.id === 'scratch' ? 'scratch' : p.id === 'out' ? 'out' : 'table';
      lines.push(`      memset(${buffer}, 0, ${count});`);
    } else {
      buffer = `in[${buffers++}]`;
      lines.push(`      get_array(${buffer});`);
    }
    if (written(p)) after.push(`      put(${buffer}, ${count});`);
    return `(void *)${buffer}`;
  });
  lines.push(`      status = ${f.name}(${[...args, '&detail'].join(', ')});`,
    '      put_status(status, &detail);', ...after, '      break; }');
  return lines.join('\n');
}
const c = `#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_acoustics.h"
typedef union { double d; float f; size_t u; uint32_t w; int32_t i; unsigned char b[8]; } slot;
static FILE *input, *output;
static double in[3][150000], out[150000], table[150000], scratch[150000];
static void get(void *to, size_t n) { if (n && fread(to, 1, n, input) != n) exit(2); }
static void put(const void *from, size_t n) { if (n && fwrite(from, 1, n, output) != n) exit(3); }
static void get_array(double *to) { slot s; get(&s, 8); memset(to, 0, 1200000); get(to, s.w); }
static void put_status(int32_t status, const rm_acoustics_error_detail *d) {
  slot s; memset(&s, 0, 8); s.i = status; put(&s, 8); put(d, sizeof *d); }
int main(void) {
  slot id, s[${slots}]; int32_t status, code; rm_acoustics_error_detail detail;
  input = fopen("cases.bin", "rb"); output = fopen("c.bin", "wb");
  if (!input || !output) return 1;
  while (fread(&id, 1, 8, input) == 8) {
    switch (id.i) {
${functions.map(cCase).join('\n')}
    default: return 4;
    }
  }
  if (fclose(output)) return 5;
  puts(rm_acoustics_${C_NAMES[0]}());
  for (code = 0; code <= 6; code++)
    printf("%d\\n%s\\n", (int)rm_acoustics_${C_NAMES[1]}(code), rm_acoustics_${C_NAMES[2]}(code));
  return 0;
}
`;
writeFileSync(join(out, 'calls.cob'), cobol);
writeFileSync(join(out, 'calls.c'), c);

// ---- build and run: static library, then shared library ----
const lib = join(root, 'target/release');
const system = ['-ldl', '-lpthread', '-lm'];
const run = (command, args, env = {}) => execFileSync(command, args,
  { cwd: out, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, ...env }, maxBuffer: 1 << 26 });
run('cc', ['-std=c99', '-I', join(root, 'capi/include'), 'calls.c',
  join(lib, 'libricemath_acoustics_capi.a'), ...system, '-o', 'calls-c']);
const cText = run('./calls-c', []);
const expected = readFileSync(join(out, 'c.bin'));
// The header gives the C compiler the prototypes: without them a float goes as a double.
const cobc = ['-x', '-free', '-fstatic-call', '-fno-gen-c-decl-static-call',
  '-A', `-include ricemath_acoustics.h -I${join(root, 'capi/include')} -Wno-incompatible-pointer-types`,
  '-I', join(root, 'cobol/copy'), 'calls.cob'];
const builds = [
  ['static', [...cobc, join(lib, 'libricemath_acoustics_capi.a'), ...system, '-o', 'calls-static'], {}],
  ['shared', [...cobc, '-L', lib, '-lricemath_acoustics_capi', '-o', 'calls-shared'], { LD_LIBRARY_PATH: lib }],
];
for (const [kind, args, env] of builds) {
  run('cobc', args);
  const text = run(`./calls-${kind}`, [], env);
  if (text !== cText) fail(`${kind}: version or error texts differ from C:\n${text}\n${cText}`);
  if (!readFileSync(join(out, 'cobol.bin')).equals(expected)) fail(`${kind}: COBOL results differ from the C results`);
}

// ---- the results against the fixtures ----
const results = readFileSync(join(out, 'cobol.bin'));
let offset = 0;
let replayed = 0;
const accepted = new Set();
const refused = new Set();
for (const test of cases) {
  const f = functions[test.id];
  const status = results.readInt32LE(offset);
  offset += 8 + 208;
  let value;
  for (const p of f.params.filter(written)) {
    const count = p.len < 0 ? 1 : test.values[p.len] * p.row;
    if (p.id === (test.pick ?? 'out')) {
      let index = test.sample ?? 0;
      if (f.base === 'band_edges') index = ['lower', 'centre', 'upper'].indexOf(test.row?.variant);
      const size = f.base === 'band_edges' ? SIZE[p.type] / 3 : SIZE[p.type];
      const start = offset + Math.max(index, 0) * size;
      if (p.type === 'int32_t') value = results.readInt32LE(start);
      else if (size === 8) value = results.readDoubleLE(start);
      else value = results.readFloatLE(start);
    }
    offset += count * SIZE[p.type];
  }
  if (status === 0) accepted.add(f.name); else refused.add(f.name);
  if (test.accept && status !== 0) fail(`${f.name}: valid input gave status ${status}`);
  // A table of one identity section: the filter returns its input, the response is 0 dB.
  if (test.accept && f.base === 'sos_filter') {
    const at = f.params.findIndex((p) => p.id === 'out');
    const sizeOut = SIZE[f.params[at].type];
    const start = offset - test.values[f.params[at].len] * sizeOut;
    DEFAULTS.input.forEach((x, i) => {
      const y = sizeOut === 8 ? results.readDoubleLE(start + i * 8) : results.readFloatLE(start + i * 4);
      if (Math.abs(y - x) > (f.f32 ? 1e-6 : 1e-15)) fail(`${f.name}: identity section changed sample ${i}: ${y}`);
    });
  }
  if (test.accept && f.base === 'sos_response_db' && !(Math.abs(value) < 1e-9)) {
    fail(`${f.name}: identity section gave ${value} dB`);
  }
  if (test.reject && status === 0) fail(`${f.name}: rejected input gave status 0`);
  if (!test.row) continue;
  replayed += 1;
  const { label, error, o, tolerance } = test.row;
  if (error !== '-') {
    const kind = error === 'NoValue' ? 2 : 1;
    if (status % 256 !== kind) fail(`${label}: status ${status}, want kind ${kind}`);
  } else if (status !== 0) fail(`${label}: status ${status}`);
  else if (!(f.base === 'band_index' ? value === o : Math.abs(value - o) <= tolerance)) {
    fail(`${label}: got ${value}, want ${o}`);
  }
}
if (offset !== results.length) fail(`result file: read ${offset} of ${results.length} bytes`);
for (const f of functions) {
  if (closed.has(f.base)) continue;
  if (!accepted.has(f.name) || !refused.has(f.name)) fail(`${f.name}: not called with both outcomes`);
}
if (failures.length) {
  console.error(failures.slice(0, 40).join('\n'));
  console.error(`${failures.length} failures`);
  process.exit(1);
}
console.log(`COBOL TESTS OK: ${functions.length + C_NAMES.length} functions, ${replayed} fixture rows, ${dataRows} rows of tests/data`);
