/** Named access to the allocation-owning WebAssembly ABI; all math stays in Rust. */
import { NUMBER_FORMS } from './number-forms.js';
/** @typedef {import('./acoustics.d.ts').Functions} Functions */
/** @typedef {import('./acoustics.d.ts').NumericArray} NumericArray */
/** C error kinds; a full C status may also encode a parameter position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** A failed core call, including its full C status and core argument name. */
export class AcousticsError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'AcousticsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module name, argument names. [] flattens an array; ^ prepends its length.
// [3] also checks a fixed array length; /6 prepends an SOS row count.
/** @type {[string, string, string][]} */
const MEMBERS = [
  ['dbFromPowerRatio', 'db_from_power_ratio', 'ratio'],
  ['dbFromAmplitudeRatio', 'db_from_amplitude_ratio', 'ratio'],
  ['powerRatioFromDb', 'power_ratio_from_db', 'level'],
  ['amplitudeRatioFromDb', 'amplitude_ratio_from_db', 'level'],
  ['dbSum', 'db_sum', 'levels[]'],
  ['dbMean', 'db_mean', 'levels[]'],
  ['dbDifference', 'db_difference', 'total background'],
  ['speedOfSoundAir', 'speed_of_sound_air', 'temperature'],
  ['airDensity', 'air_density', 'temperature pressure'],
  ['characteristicImpedanceAir', 'characteristic_impedance_air', 'temperature pressure'],
  ['wavelength', 'wavelength', 'speed frequency'],
  ['massLawNormal', 'mass_law_normal', 'surface_mass frequency impedance'],
  ['massLawDiffuse', 'mass_law_diffuse', 'surface_mass frequency impedance limit_angle'],
  ['criticalFrequency', 'critical_frequency', 'speed thickness young_modulus density poisson_ratio'],
  ['exactCentreFrequency', 'exact_centre_frequency', 'fraction index'],
  ['bandEdges', 'band_edges', 'fraction index'],
  ['bandIndex', 'band_index', 'fraction frequency'],
  ['aWeighting', 'a_weighting', 'frequency'],
  ['cWeighting', 'c_weighting', 'frequency'],
  ['frequencyWeighting', 'frequency_weighting', 'weighting frequency'],
  ['equivalentLevel', 'equivalent_level', 'reference pressures[]'],
  ['exposureLevel', 'exposure_level', 'sample_rate reference pressures[]'],
  ['exposureLevelFromLeq', 'exposure_level_from_leq', 'leq duration'],
  ['exceedanceLevel', 'exceedance_level', 'percent levels[]'],
  ['absorptionArea', 'absorption_area', '^areas[] coefficients[]'],
  ['meanAbsorptionCoefficient', 'mean_absorption_coefficient', '^areas[] coefficients[]'],
  ['sabineReverberationTime', 'sabine_reverberation_time', 'volume absorption_area speed attenuation'],
  ['eyringReverberationTime', 'eyring_reverberation_time', 'volume surface_area mean_coefficient speed attenuation'],
  ['millingtonReverberationTime', 'millington_reverberation_time', 'volume speed attenuation ^areas[] coefficients[]'],
  ['schroederDecay', 'schroeder_decay', 'impulse[]'],
  ['decayTime', 'decay_time', 'sample_rate range impulse[]'],
  ['decayTimeBetween', 'decay_time_between', 'sample_rate start_db end_db impulse[]'],
  ['clarity', 'clarity', 'sample_rate early_time impulse[]'],
  ['definition', 'definition', 'sample_rate early_time impulse[]'],
  ['centreTime', 'centre_time', 'sample_rate impulse[]'],
  ['molarMassHumidAir', 'molar_mass_humid_air', 'vapour_fraction'],
  ['heatCapacityRatioHumidAir', 'heat_capacity_ratio_humid_air', 'vapour_fraction'],
  ['speedOfSoundHumidAir', 'speed_of_sound_humid_air', 'temperature vapour_fraction'],
  ['humidAirDensity', 'humid_air_density', 'temperature pressure vapour_fraction'],
  ['bandFilter', 'band_filter', 'fraction index order sample_rate'],
  ['exponentialMeanSquares', 'exponential_mean_squares', 'sample_rate time_constant pressures[]'],
  ['maxTimeWeightedLevel', 'max_time_weighted_level', 'sample_rate time_constant reference pressures[]'],
  ['peakLevel', 'peak_level', 'reference pressures[]'],
  ['dailyExposureLevel', 'daily_exposure_level', 'reference_duration ^levels[] durations[]'],
  ['noiseDose', 'noise_dose', 'criterion_level criterion_duration exchange_rate threshold ^levels[] durations[]'],
  ['allowedDuration', 'allowed_duration', 'level criterion_level criterion_duration exchange_rate'],
  ['doseToTwa', 'dose_to_twa', 'dose criterion_level exchange_rate'],
  ['sabineAbsorptionArea', 'sabine_absorption_area', 'volume reverberation_time speed attenuation'],
  ['eyringMeanCoefficient', 'eyring_mean_coefficient', 'volume surface_area reverberation_time speed attenuation'],
  ['roomConstant', 'room_constant', 'absorption_area mean_coefficient'],
  ['criticalDistance', 'critical_distance', 'directivity room_constant'],
  ['directReverberantLevel', 'direct_reverberant_level', 'power_level directivity distance room_constant'],
  ['schroederFrequency', 'schroeder_frequency', 'reverberation_time volume speed'],
  ['rectangularModeFrequency', 'rectangular_mode_frequency', 'speed lengths[3] orders[3]'],
  ['modeCount', 'mode_count', 'volume area edge_length frequency speed'],
  ['modalDensity', 'modal_density', 'volume area edge_length frequency speed'],
  ['meanFreePath', 'mean_free_path', 'volume area'],
  ['fitzroyReverberationTime', 'fitzroy_reverberation_time', 'volume speed areas[3] coefficients[3]'],
  ['weightingFilter', 'weighting_filter', 'weighting sample_rate'],
  ['sosResponseDb', 'sos_response_db', 'frequency sample_rate sos[]'],
  ['sosFilter', 'sos_filter', 'sos/6 state[] input[]'],
  ['weightedBandLevels', 'weighted_band_levels', 'weighting fraction first_index band_levels[]'],
  ['weightedTotalLevel', 'weighted_total_level', 'weighting fraction first_index band_levels[]'],
  ['recordingBandLevels', 'recording_band_levels', 'fraction first_index order sample_rate calibration reference bands samples[]'],
  ['recordingTotalLevel', 'recording_total_level', 'weighting sample_rate calibration reference samples[]'],
  ['recordingLevelSeries', 'recording_level_series', 'weighting sample_rate calibration reference time_constant samples[]'],
  ['programmeLoudness', 'programme_loudness', 'layout frames sample_rate samples[]'],
  ['highestBandIndex', 'highest_band_index', 'fraction sample_rate'],
  ['calibrationFactor', 'calibration_factor', 'known_rms samples[]'],
  ['calibrationLevelU', 'calibration_level_u', 'calibration calibration_u'],
  ['bandBankDesign', 'band_bank_design', 'fraction first_index order sample_rate bands'],
  ['bandBankAccumulate', 'band_bank_accumulate', 'order sos/6 state[] calibration ^energy[] samples[]'],
  ['bandBankLevels', 'band_bank_levels', 'count reference energy[]'],
  ['weightedEnergyAccumulate', 'weighted_energy_accumulate', 'sos/6 state[] calibration energy samples[]'],
  ['channelWeights', 'channel_weights', 'layout'],
  ['kWeightingDesign', 'k_weighting_design', 'sample_rate'],
  ['segmentLength', 'segment_length', 'sample_rate'],
  ['segmentPowers', 'segment_powers', 'frames sample_rate ^weights[] state[] samples[]'],
  ['loudnessFromPower', 'loudness_from_power', 'power'],
  ['loudnessFromPowerU', 'loudness_from_power_u', 'power power_u'],
  ['windowedLoudness', 'windowed_loudness', 'window segments[]'],
  ['momentaryLoudnessSeries', 'momentary_loudness_series', 'segments[]'],
  ['shortTermLoudnessSeries', 'short_term_loudness_series', 'segments[]'],
  ['integratedLoudness', 'integrated_loudness', 'segments[]'],
  ['levelSumAndDistance', 'level_sum_and_distance', 'reference_distance distance levels[]'],
];
const ARRAYS = new Set(['schroeder_decay', 'band_filter', 'exponential_mean_squares',
  'weighting_filter', 'sos_filter', 'weighted_band_levels', 'recording_band_levels',
  'recording_level_series', 'band_bank_design', 'band_bank_accumulate', 'band_bank_levels', 'weighted_energy_accumulate', 'channel_weights',
  'k_weighting_design', 'segment_powers', 'windowed_loudness', 'momentary_loudness_series', 'short_term_loudness_series']);
/** @param {string} reason @returns {never} */
function bad(reason) { throw new AcousticsError(STATUS.BAD_CALL, 'bad_call', '', reason); }

/** Read one argument of an uncertain call: a number or a plain { value, stdDev } record.
 * Records are independent; any other object (for example a RiceMath Uncertain) is refused.
 * @param {string} param @param {unknown} arg @returns {[number, number]} */
function reading(param, arg) {
  if (typeof arg === 'number') return [arg, 0];
  if (arg === null || typeof arg !== 'object') return bad(`expected number or { value, stdDev }: ${param}`);
  const proto = Object.getPrototypeOf(arg);
  const keys = Object.keys(arg);
  if ((proto !== Object.prototype && proto !== null) || keys.some((k) => k !== 'value' && k !== 'stdDev'))
    throw new AcousticsError(STATUS.BAD_CALL, 'bad_call', param,
      'a RiceMath Uncertain object is not accepted: its correlations would be lost; pass a { value, stdDev } record');
  const { value, stdDev } = /** @type {{ value?: unknown, stdDev?: unknown }} */ (arg);
  if (typeof value !== 'number') return bad(`expected number: ${param}.value`);
  if (typeof stdDev !== 'number') return bad(`expected number: ${param}.stdDev`);
  return [value, stdDev];
}

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it). */
const PACKAGED = 'acoustics.wasm';

/** Read the packaged module: the file system in Node (file: URL), fetch otherwise.
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
async function packaged() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: the wrapper keeps no static Node import, so browsers load it too.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate supplied bytes or a compiled module, without imports; with no argument,
 * the module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./acoustics.d.ts').Acoustics>}
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const loaded = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(bytes, {}));
  const instance = loaded instanceof WebAssembly.Instance ? loaded : loaded.instance;
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports['memory']);
  /** @param {string} name @param {...number} args @returns {number} */
  const abi = (name, ...args) => {
    const fn = /** @type {(...args: number[]) => number} */ (exports[`rm_acoustics_wasm_${name}`]);
    return fn(...args);
  };
  /** @param {number} ptr @param {number} [limit] */
  const text = (ptr, limit = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, limit);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(bytes.subarray(0, end < 0 ? bytes.length : end));
  };
  const functionNames = Object.freeze(Array.from({ length: abi('function_count') },
    (_, i) => text(abi('function_name', i))));
  const numbers = new Map(functionNames.map((name, i) => [name, i]));
  // Older modules have no uncertain calls; the table is then empty.
  const uncertainCount = typeof exports['rm_acoustics_wasm_u_count'] === 'function' ? abi('u_count') : 0;
  const uncertainNumbers = new Map(Array.from({ length: uncertainCount },
    (_, i) => /** @type {[string, number]} */ ([text(abi('u_name', i)), i])));
  /** @param {boolean} single @returns {Functions} */
  const precision = (single) => {
    /** @param {Map<string, number>} table @param {string} name @param {NumericArray} args
     * @param {string} entry @returns {number[]} */
    const invoke = (table, name, args, entry) => {
      const id = table.get(name);
      if (id === undefined) return bad(`unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216)
        return bad('invalid argument count');
      // Copy first: callers can supply a view of memory invalidated by args().
      const slots = Array.from(args);
      const ptr = abi('args', slots.length);
      if (!ptr) return bad('argument allocation failed');
      new Float64Array(memory.buffer, ptr, slots.length).set(slots);
      const status = abi(entry, id);
      if (status) {
        const detail = abi('error_ptr');
        const code = text(abi('status_name', status));
        throw new AcousticsError(status, code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const result = abi('result_ptr'), length = abi('result_len');
      return Array.from(new Float64Array(memory.buffer, result, length));
    };
    /** @param {string} name @param {NumericArray} args @returns {number[]} */
    const call = (name, args) => invoke(numbers, name, args, single ? 'call_f32' : 'call');
    /** Uncertain call of a function that has one; see docs/wasm.md.
     * @param {string} member @param {string} name @param {string[]} params
     * @param {readonly unknown[]} args @returns {import('./acoustics.d.ts').Measured} */
    const measured = (member, name, params, args) => {
      const pre = /** @type {number[]} */ ([]), values = /** @type {number[]} */ ([]),
        devs = /** @type {number[]} */ ([]);
      params.forEach((param, i) => {
        const arg = args[i];
        if (param === 'weighting') {
          if (typeof arg !== 'number') bad(`expected number: ${param}`);
          pre.push(/** @type {number} */ (arg));
          return;
        }
        const [value, stdDev] = reading(param, arg);
        values.push(value);
        devs.push(stdDev);
      });
      const r = invoke(uncertainNumbers, name, [...pre, ...values, ...devs],
        single ? 'call_u_f32' : 'call_u');
      const warnings = r[2] > 0 ? [`near_limit: ${params[r[2] - 1]}`] : [];
      for (const w of warnings) console.warn(`${member}: ${w}`);
      return Object.freeze({ value: r[0], stdDev: r[1], gradient: r.slice(3),
        warnings, unavailable: Object.freeze({}) });
    };
    /** @type {Record<string, Function>} */
    const functions = { call };
    for (const [member, name, signature] of MEMBERS) {
      const params = signature.split(' ');
      /** @param {...(number | NumericArray)} args */
      functions[member] = (...args) => {
        if (args.length !== params.length) return bad(`invalid arguments for ${member}`);
        /** @type {number[]} */
        const slots = [];
        let record = false;
        params.forEach((param, i) => {
          const value = args[i];
          if (param.includes('[') || param.includes('/')) {
            if (typeof value === 'number' || value == null) return bad(`expected array: ${param}`);
            if (param.endsWith('[3]') && value.length !== 3) return bad(`expected three elements: ${param}`);
            if (param.startsWith('^')) slots.push(value.length);
            if (param.endsWith('/6')) {
              const state = args[i + 1];
              if (value.length % 6 || typeof state === 'number' ||
                  state.length !== value.length / 3) return bad('invalid SOS or state length');
              slots.push(value.length / 6);
            }
            for (let j = 0; j < value.length; j++) slots.push(value[j]);
          } else {
            // Records are looked for only after a nonnumeric argument is found.
            if (typeof value !== 'number') { record = true; return; }
            slots.push(value);
          }
        });
        if (record) {
          if (uncertainNumbers.has(name)) return measured(member, name, params, args);
          const first = params.findIndex((p, i) => !/[[/]/.test(p) && typeof args[i] !== 'number');
          return bad(`expected number: ${params[first]}`);
        }
        const result = call(name, slots);
        if (name === 'band_edges') return Object.freeze({ lower: result[0], centre: result[1], upper: result[2] });
        if (name === 'level_sum_and_distance') {
          return Object.freeze({ levelSum: result[0], attenuation: result[1], level: result[2],
            loudest: result[3], aboveLoudest: result[4] });
        }
        return ARRAYS.has(name) ? result : result[0];
      };
    }
    return /** @type {Functions} */ (/** @type {unknown} */ (functions));
  };
  const f64 = precision(false), f32 = precision(true);
  const tables = [f64, f32].map((f) => /** @type {Record<string, Function>} */ (/** @type {unknown} */ (f)));
  for (const [member, name, real, single, ratio, integerExport] of NUMBER_FORMS) {
    for (const table of tables) {
      if (single) table[`${member}F32`] = (...args) => {
        if (args.length !== real.length) return bad(`invalid arguments for ${member}F32`);
        const rounded = args.map((arg, i) => {
          if (typeof arg === 'number') return real[i] ? Math.fround(arg) : arg;
          if (arg !== null && typeof arg === 'object' && typeof arg.length === 'number')
            return Array.from(arg, (x) => real[i] ? Math.fround(/** @type {number} */ (x)) : x);
          return bad(`expected number or numeric array for ${member}F32`);
        });
        return tables[1][member](...rounded);
      };
      if (ratio !== '-') table[`${member}Ratio`] = (...args) => {
        if (args.length !== real.length) return bad(`invalid arguments for ${member}Ratio`);
        // The args buffer is caller-owned storage during this synchronous C call.
        const ptr = abi('args', args.length * 2 + 40);
        if (!ptr) return bad('argument allocation failed');
        const view = new DataView(memory.buffer);
        const integerOnly = integerExport !== '' && args.every((arg, i) => !real[i] || typeof arg === 'bigint');
        const cargs = args.map((arg, i) => {
          if (!real[i]) {
            const unsigned = (name === 'band_index' || name === 'highest_band_index') && i === 0;
            if (typeof arg !== 'number' || !Number.isInteger(arg) ||
              arg < (unsigned ? 0 : -2147483648) || arg > (unsigned ? 4294967295 : 2147483647))
              return bad('invalid integer argument');
            return arg;
          }
          const pair = typeof arg === 'bigint' ? { num: arg, den: 1n } : arg;
          if (!pair || typeof pair.num !== 'bigint' || typeof pair.den !== 'bigint')
            return bad('expected bigint or { num, den } with bigint parts');
          for (const value of [pair.num, pair.den])
            if (value < -(1n << 63n) || value >= (1n << 63n)) return bad('integer outside signed 64-bit range');
          if (pair.den === 0n) return bad('zero denominator');
          const address = ptr + i * 16;
          view.setBigInt64(address, pair.num, true);
          view.setBigInt64(address + 8, pair.den, true);
          return integerOnly ? pair.num : address;
        });
        const out = ptr + args.length * 16, detail = out + 16;
        const fn = /** @type {(...args: (number | bigint)[]) => number} */ (exports[integerOnly ? integerExport : `rm_acoustics_${name}_ratio`]);
        if (typeof fn !== 'function') return bad(`missing ratio export: ${name}`);
        const status = fn(...cargs, out, detail);
        if (status) throw new AcousticsError(status, text(abi('status_name', status)),
          text(detail + 48, 32), text(detail + 80, 128));
        const result = new DataView(memory.buffer);
        if (ratio === 'exact') return Object.freeze({ num: result.getBigInt64(out, true), den: result.getBigInt64(out + 8, true) });
        if (name === 'band_index' || name === 'highest_band_index') return result.getInt32(out, true);
        if (name === 'segment_length') return result.getUint32(out, true);
        return result.getFloat64(out, true);
      };
    }
  }
  Object.freeze(f64); Object.freeze(f32);
  return { version: text(abi('version')), exports, functionNames, f64, f32 };
}
