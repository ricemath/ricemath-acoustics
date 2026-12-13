import re, subprocess, sys, os
import importlib.util
HERE = os.path.dirname(os.path.abspath(__file__))
os.chdir(sys.argv[1])
fx = open('docs/pages/functions.md').read()
old = open(HERE + '/old_perl.md').read()
B = "https://github.com/ricemath/ricemath-acoustics/blob/main/"
spec = importlib.util.spec_from_file_location('cp', 'tools/check_pages.py')
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)

secs = cp.sections(fx)
secs = {k: v for k, v in secs.items() if re.fullmatch(r"\w+", k)}


def field(body, key):
    m = re.search(r"\*\*%s:\*\*[ \t]*\n?(.*?)(?=\n\*\*|\Z)" % re.escape(key), body, re.S)
    return m.group(1).strip() if m else ''


rows = re.findall(r"^\| `(\w+)`, `\w+_f32` \| (?:`([^`]*)`)? ?\| (.*?) \|$", old, re.M)
sig = {n: [a.strip() for a in args.split(',') if a.strip()] for n, args, _ in rows}
INT = {'fraction', 'index', 'order', 'first_index', 'range', 'weighting'}
ARR = {'impulse', 'out', 'scratch', 'levels', 'pressures', 'areas', 'coefficients', 'durations', 'lengths', 'orders', 'sos', 'state', 'input', 'band_levels'}
IMP = "[ map { exp( -$_ / 100 ) } 0 .. 999 ]"
EX = {
    'speed_of_sound_air': 'printf "%.3f m/s\\n", speed_of_sound_air(293.15);',
    'air_density': 'printf "%.4f kg/m3\\n", air_density( 293.15, 101325 );',
    'characteristic_impedance_air': 'printf "%.3f Pa s/m\\n", characteristic_impedance_air( 293.15, 101325 );',
    'wavelength': 'printf "%.4f m\\n", wavelength( 343, 1000 );',
    'exact_centre_frequency': 'printf "%.3f Hz\\n", exact_centre_frequency( 3, 0 );',
    'band_edges': 'my $band = band_edges( 3, 0 );\nprintf "%.3f %.3f %.3f Hz\\n", @{$band}{qw(lower centre upper)};',
    'band_index': 'printf "%d\\n", band_index( 3, 1000 );',
    'db_from_power_ratio': 'printf "%.3f dB\\n", db_from_power_ratio(100);',
    'db_from_amplitude_ratio': 'printf "%.3f dB\\n", db_from_amplitude_ratio(10);',
    'power_ratio_from_db': 'printf "%.3f\\n", power_ratio_from_db(30);',
    'amplitude_ratio_from_db': 'printf "%.3f\\n", amplitude_ratio_from_db(40);',
    'db_sum': 'printf "%.3f dB\\n", db_sum( [ 60, 60 ] );',
    'db_mean': 'printf "%.3f dB\\n", db_mean( [ 60, 70 ] );',
    'db_difference': 'printf "%.3f dB\\n", db_difference( 70, 60 );',
    'schroeder_decay': 'my @out = (0) x 4;\nschroeder_decay( [ 1, 0.5, 0.25, 0.125 ], \\@out );\nprintf "%.3f\\n", $_ for @out;',
    'decay_time': 'my $impulse = %s;\nmy @scratch = (0) x 1000;\nprintf "%%.4f s\\n", decay_time( $impulse, 1000, 1, \\@scratch );' % IMP,
    'decay_time_between': 'my $impulse = %s;\nmy @scratch = (0) x 1000;\nprintf "%%.4f s\\n", decay_time_between( $impulse, 1000, -5, -25, \\@scratch );' % IMP,
    'equivalent_level': 'printf "%.3f dB\\n", equivalent_level( [ 0.1, -0.1, 0.1, -0.1 ], 0.00002 );',
    'exposure_level': 'printf "%.3f dB\\n", exposure_level( [ 0.1, -0.1, 0.1, -0.1 ], 4, 0.00002 );',
    'exposure_level_from_leq': 'printf "%.3f dB\\n", exposure_level_from_leq( 70, 3600 );',
    'exceedance_level': 'my @levels = ( 50, 60, 70, 80 );\nprintf "%.3f dB\\n", exceedance_level( \\@levels, 10 );',
    'mass_law_normal': 'printf "%.3f dB\\n", mass_law_normal( 10, 1000, 413.3 );',
    'mass_law_diffuse': 'printf "%.3f dB\\n", mass_law_diffuse( 10, 1000, 413.3, 1.3 );',
    'critical_frequency': 'printf "%.1f Hz\\n", critical_frequency( 343, 0.01, 70e9, 2500, 0.22 );',
    'absorption_area': 'printf "%.3f m2\\n", absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] );',
    'mean_absorption_coefficient': 'printf "%.4f\\n", mean_absorption_coefficient( [ 10, 20 ], [ 0.2, 0.5 ] );',
    'sabine_reverberation_time': 'printf "%.3f s\\n", sabine_reverberation_time( 200, 20, 343, 0 );',
    'eyring_reverberation_time': 'printf "%.3f s\\n", eyring_reverberation_time( 200, 220, 0.1, 343, 0 );',
    'millington_reverberation_time': 'printf "%.3f s\\n", millington_reverberation_time( 200, [ 100, 120 ], [ 0.1, 0.2 ], 343, 0 );',
    'clarity': 'my $impulse = %s;\nprintf "%%.3f dB\\n", clarity( $impulse, 1000, 0.05 );' % IMP,
    'definition': 'my $impulse = %s;\nprintf "%%.4f\\n", definition( $impulse, 1000, 0.05 );' % IMP,
    'centre_time': 'my $impulse = %s;\nprintf "%%.4f s\\n", centre_time( $impulse, 1000 );' % IMP,
    'a_weighting': 'printf "%.3f dB\\n", a_weighting(100);',
    'c_weighting': 'printf "%.3f dB\\n", c_weighting(100);',
    'frequency_weighting': 'printf "%.3f dB\\n", frequency_weighting( 0, 100 );',
}


import ctypes, math
LIB = ctypes.CDLL('target/release/libricemath_acoustics_capi.so')
IMPV = [math.exp(-i / 100) for i in range(1000)]
PY = {
    'speed_of_sound_air': [293.15], 'air_density': [293.15, 101325.0],
    'characteristic_impedance_air': [293.15, 101325.0], 'wavelength': [343.0, 1000.0],
    'exact_centre_frequency': [('u', 3), ('i', 0)], 'band_edges': [('u', 3), ('i', 0)],
    'band_index': [('u', 3), 1000.0], 'db_from_power_ratio': [100.0], 'db_from_amplitude_ratio': [10.0],
    'power_ratio_from_db': [30.0], 'amplitude_ratio_from_db': [40.0], 'db_sum': [[60.0, 60.0]],
    'db_mean': [[60.0, 70.0]], 'db_difference': [70.0, 60.0],
    'schroeder_decay': [[1.0, 0.5, 0.25, 0.125], [0.0] * 4],
    'decay_time': [IMPV, 1000.0, ('i', 1), [0.0] * 1000],
    'decay_time_between': [IMPV, 1000.0, -5.0, -25.0, [0.0] * 1000],
    'equivalent_level': [[0.1, -0.1, 0.1, -0.1], 0.00002],
    'exposure_level': [[0.1, -0.1, 0.1, -0.1], 4.0, 0.00002], 'exposure_level_from_leq': [70.0, 3600.0],
    'exceedance_level': [[50.0, 60.0, 70.0, 80.0], 10.0], 'mass_law_normal': [10.0, 1000.0, 413.3],
    'mass_law_diffuse': [10.0, 1000.0, 413.3, 1.3], 'critical_frequency': [343.0, 0.01, 70e9, 2500.0, 0.22],
    'absorption_area': [[10.0, 20.0], [0.2, 0.5]], 'mean_absorption_coefficient': [[10.0, 20.0], [0.2, 0.5]],
    'sabine_reverberation_time': [200.0, 20.0, 343.0, 0.0],
    'eyring_reverberation_time': [200.0, 220.0, 0.1, 343.0, 0.0],
    'millington_reverberation_time': [200.0, [100.0, 120.0], [0.1, 0.2], 343.0, 0.0],
    'clarity': [IMPV, 1000.0, 0.05], 'definition': [IMPV, 1000.0, 0.05], 'centre_time': [IMPV, 1000.0],
    'a_weighting': [100.0], 'c_weighting': [100.0], 'frequency_weighting': [('i', 0), 100.0],
}
class Band(ctypes.Structure):
    _fields_ = [('lower', ctypes.c_double), ('centre', ctypes.c_double), ('upper', ctypes.c_double)]
class Detail(ctypes.Structure):
    _fields_ = [('code', ctypes.c_int32), ('set', ctypes.c_uint32), ('expected', ctypes.c_uint64), ('found', ctypes.c_uint64),
                ('index', ctypes.c_uint64), ('ev', ctypes.c_double), ('fv', ctypes.c_double),
                ('field', ctypes.c_char * 32), ('reason', ctypes.c_char * 128)]


def replay(name):
    """Call the C library (the same one the Perl module loads) and give the result values."""
    args, keep = [], []
    for a in PY[name]:
        if isinstance(a, list):
            arr = (ctypes.c_double * len(a))(*a)
            keep.append(arr)
            args += [arr, ctypes.c_size_t(len(a))]
        elif isinstance(a, tuple):
            args.append({'u': ctypes.c_uint32, 'i': ctypes.c_int32}[a[0]](a[1]))
        else:
            args.append(ctypes.c_double(a))
    out = Band() if name == 'band_edges' else ctypes.c_double()
    det = Detail()
    f = getattr(LIB, 'rm_acoustics_' + name)
    if name == 'schroeder_decay':
        args = args[:2] + [args[2], args[3]]
    else:
        args.append(ctypes.byref(out))
    args.append(ctypes.byref(det))
    f.restype = ctypes.c_int32
    st = f(*args)
    assert st == 0, (name, st, det.field, det.reason)
    if name == 'band_edges':
        return [out.lower, out.centre, out.upper]
    if name == 'schroeder_decay':
        return list(keep[1])
    return [out.value]


def run(name, body):
    src = "use strict;\nuse warnings;\nuse Math::RiceMath::Acoustics qw(%s);\n\n%s\n" % (name, body)
    fmt = re.search(r'printf "([^"]*)\\n"', body).group(1)
    vals = replay(name)
    if name == 'schroeder_decay':
        return src, "".join((fmt % v) + "\n" for v in vals)
    return src, (fmt % tuple(vals)) + "\n"


def unit(t):
    first = t.split('. ')[0]
    m = re.search(r"\b(?:in|of) ([^.,:]*?\(([^)]+)\))", first)
    if m:
        return m.group(2)
    m = re.search(r"\bin (Hz|dB|seconds|metres|radians|pascal)", first)
    return m.group(1) if m else 'none'


def inputs_table(name, body):
    items = re.findall(r"^- `(\w+)`: (.*)$", field(body, 'Inputs'), re.M)
    out = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for n, t in items:
        ty = 'integer' if n in INT else ('array reference of numbers' if n in ARR else 'number')
        sents = re.split(r"(?<=[.])\s+", t)
        meaning, limits = sents[0], ' '.join(sents[1:]) or 'none'
        if n == 'weighting':
            meaning, limits = "which weighting: A is 0, C is 1, Z is 2.", "0, 1 or 2."
        if n == 'range':
            meaning, limits = "which part of the decay curve: EarlyDecay is 0 (0 to -10 dB), T20 is 1 (-5 to -25 dB), T30 is 2 (-5 to -35 dB).", "0, 1 or 2."
        out.append("| `%s` | %s | %s | %s | %s |" % (n, ty, unit(t), meaning, limits))
        assert n in sig[name], (name, n, sig[name])
    return "\n".join(out)


parts = []
for name in secs:
    body = secs[name]
    plain = field(body, 'In plain words')
    args = ', '.join(sig[name])
    call = "`%s( %s )` from module `Math::RiceMath::Acoustics`. Import it with `use Math::RiceMath::Acoustics qw(%s);`. The single-precision twin is `%s_f32`. It takes the same arguments." % (name, args, name, name)
    res = field(body, 'Result')
    if name == 'band_edges':
        res = "A hash reference with the keys `lower`, `centre` and `upper`. Each value is a number in Hz. " + res
    elif name == 'schroeder_decay':
        res = "The call returns `undef`. It writes the curve (dB) into the array that `out` refers to. The curve starts at 0 dB and does not rise."
    else:
        res = "Perl number. " + res[0].upper() + res[1:]
    fails = field(body, 'It fails when')
    errs = ("The call throws an exception object. Class `Math::RiceMath::Acoustics::Error::InvalidInput` means a bad input: correct the input that the `field` method names. "
            "Class `Math::RiceMath::Acoustics::Error::NoValue` means that no result exists for these inputs: change the inputs. Causes: " + fails)
    src, outp = run(name, EX[name])
    sec = ("### `%s`\n\n- **In plain words:** %s\n- **Call:** %s\n- **Inputs:**\n\n%s\n\n- **Result:** %s\n- **Errors:** %s\n"
           "- **Example:**\n\n```perl\n%s```\n\n```text\n%s```\n\n- **Method:** %s\n") % (
        name, plain, call, inputs_table(name, body), res, errs, src, outp, field(body, 'Method'))
    parts.append(sec)

table = re.search(r"^\| Functions \|.*?(?=\n\n)", old, re.S | re.M).group(0)


def lnk(m):
    n = m.group(1)
    return "[`%s`](#%s)" % (n, n) if n in secs else m.group(0)


table = re.sub(r"`(\w+)`(?=, `\w+_f32`)", lnk, table)
conv = old[old.index("Arguments below are positional"):old.index("| Functions |")].strip()
after = old[old.index("`areas`, `coefficients`"):old.index("## Errors")].strip()
errs_old = old[old.index("## Errors") + len("## Errors"):old.index("## Lint and tests")].strip()
lint = old[old.index("## Lint and tests"):old.index("## Example")].strip().replace("## Lint and tests", "### Tests and checks")
why = old[old.index("## Why this route"):old.index("## Setup")].strip().replace("## Why this route", "### Why this route")
setup_old = old[old.index("## Setup") + 8:old.index("## API")].strip()
ex_block = old[old.index("```perl\npackage main;"):].rstrip()
intro = re.search(r"^## In plain words\n\n(.*?)\n\n## Words to know", fx, re.S | re.M).group(1)
words = re.search(r"^## Words to know\n\n(.*?)\n\n## Air", fx, re.S | re.M).group(1)

page = open(HERE + '/template.md').read()
for k, v in {
    'LANGUAGES': cp.LANGUAGES, 'INTRO': intro, 'EXBLOCK': ex_block, 'CONV': conv, 'TABLE': table,
    'AFTER': after, 'WORDS': words, 'PARTS': "## Air\n\n" + "\n".join(parts), 'ERRSOLD': errs_old, 'WHY': why,
    'SETUPOLD': setup_old, 'LINT': lint, 'FOOTER': cp.FOOTER, 'B': B,
}.items():
    page = page.replace('@@' + k + '@@', v)
open('docs/perl.md', 'w').write(page)
print(len(page))
