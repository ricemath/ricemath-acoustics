"""Oracle of ricemath-acoustics: route O, route S and route X of every function.

Route O and route S are mpmath at the precision that gen_fixtures.py sets (60 digits) before it
loads this module (the constants below take that precision). Route O
is the closed form of each relation; route S is a second, independent mpmath calculation (an
other algebraic route, a direct sum, a quadrature or a search). Route X calls the Python
package acoustics (BSD-3-Clause) where it has the function, and numpy float64 of the textbook
form elsewhere. No route calls the code under test.

Each function takes the arguments of one fixture row as a list in the order of the Rust
signature (a slice is spread out; the decay and clarity rows start with the four parameters
of the test signal: ma, mb, w, n) and the variant text.
"""

import importlib
import types
from collections.abc import Callable

import mpmath as mp
import numpy as np


class NoValueError(Exception):
    """The inputs are valid, but the function has no finite value (Error::NoValue)."""


def no_value(reason: str) -> NoValueError:
    """Return the NoValueError with this reason."""
    return NoValueError(reason)


# ---- constants ---------------------------------------------------------------------------

GAMMA = mp.mpf("1.4")
R_GAS = mp.mpf("8.314462618")
M_AIR = mp.mpf("0.0289645")


def weighting_poles() -> tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf]:
    """Return f1, f2, f3, f4 of the weighting equations, derived at full precision."""
    fr = mp.mpf(1000)
    fl = mp.mpf(10) ** (mp.mpf(3) / 2)
    fh = mp.mpf(10) ** (mp.mpf(39) / 10)
    d = mp.sqrt(mp.mpf(1) / 2)
    b = (fr**2 + fl**2 * fh**2 / fr**2 - d * (fl**2 + fh**2)) / (1 - d)
    c = fl**2 * fh**2
    f1 = mp.sqrt((-b - mp.sqrt(b * b - 4 * c)) / 2)
    f4 = mp.sqrt((-b + mp.sqrt(b * b - 4 * c)) / 2)
    fa = mp.mpf(10) ** (mp.mpf(245) / 100)
    f2 = (3 - mp.sqrt(5)) / 2 * fa
    f3 = (3 + mp.sqrt(5)) / 2 * fa
    return f1, f2, f3, f4


# ---- decibel arithmetic --------------------------------------------------------------------


def _log10(v: mp.mpf) -> mp.mpf:
    if v <= 0:
        msg = "logarithm of a value that is not positive"
        raise no_value(msg)
    return mp.log10(v)


def db_from_ratio_o(ratio: mp.mpf, factor: int) -> mp.mpf:
    """Return factor log10(ratio) (route O)."""
    return factor * _log10(ratio)


def db_from_ratio_s(ratio: mp.mpf, factor: int) -> mp.mpf:
    """Return factor ln(ratio) / ln(10) (route S)."""
    if ratio <= 0:
        msg = "ratio 0"
        raise no_value(msg)
    return factor * mp.ln(ratio) / mp.ln(10)


def ratio_from_db_o(level: mp.mpf, factor: int) -> mp.mpf:
    """Return 10^(level / factor) (route O)."""
    return mp.power(10, level / factor)


def ratio_from_db_s(level: mp.mpf, factor: int) -> mp.mpf:
    """Return exp(level ln 10 / factor) (route S)."""
    return mp.exp(level * mp.ln(10) / factor)


def db_sum_o(levels: list[mp.mpf]) -> mp.mpf:
    """Return 10 log10 of the sum of the power ratios (route O)."""
    return 10 * mp.log10(mp.fsum(mp.power(10, v / 10) for v in levels))


def db_sum_s(levels: list[mp.mpf]) -> mp.mpf:
    """Return the pairwise energy sum max + 10 log10(1 + 10^(-|d| / 10)), folded (route S)."""
    acc = levels[0]
    for v in levels[1:]:
        hi, lo = max(acc, v), min(acc, v)
        acc = hi + 10 * mp.log10(1 + mp.power(10, (lo - hi) / 10))
    return acc


def db_difference_o(total: mp.mpf, background: mp.mpf) -> mp.mpf:
    """Return 10 log10(10^(total / 10) - 10^(background / 10)) (route O)."""
    return 10 * _log10(mp.power(10, total / 10) - mp.power(10, background / 10))


def db_difference_s(total: mp.mpf, background: mp.mpf) -> mp.mpf:
    """Return total + 10 log10(1 - 10^(-(total - background) / 10)) (route S)."""
    if total <= background:
        msg = "total not above background"
        raise no_value(msg)
    return total + 10 * mp.log10(-mp.expm1(-(total - background) * mp.ln(10) / 10))


# ---- air -------------------------------------------------------------------------------------


def speed_o(t: mp.mpf) -> mp.mpf:
    """Return sqrt(gamma R T / M) (route O)."""
    return mp.sqrt(GAMMA * R_GAS * t / M_AIR)


def speed_s(t: mp.mpf) -> mp.mpf:
    """Return sqrt(gamma p / rho) with rho of the ideal gas at p = 1 (route S)."""
    return mp.sqrt(GAMMA / (M_AIR / (R_GAS * t)))


def density_o(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return p M / (R T) (route O)."""
    return p * M_AIR / (R_GAS * t)


def density_s(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return p / (R_specific T) with R_specific = R / M (route S)."""
    return p / ((R_GAS / M_AIR) * t)


def impedance_o(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return p sqrt(gamma M / (R T)) (route O)."""
    return p * mp.sqrt(GAMMA * M_AIR / (R_GAS * t))


def impedance_s(t: mp.mpf, p: mp.mpf) -> mp.mpf:
    """Return rho c (route S)."""
    return density_s(t, p) * speed_s(t)


# ---- bands -----------------------------------------------------------------------------------


def band_exponent(b: int, x: int) -> mp.mpf:
    """Return the exponent e of the mid-band frequency 1000 G^e."""
    if b % 2:
        return mp.mpf(x) / b
    return mp.mpf(2 * x + 1) / (2 * b)


def band_o(b: int, x: int, field: str) -> mp.mpf:
    """Return a band field (lower, centre, upper) as 1000 G^e (route O)."""
    g = mp.power(10, mp.mpf(3) / 10)
    e = band_exponent(b, x) + {"lower": -1, "centre": 0, "upper": 1}[field] / mp.mpf(2 * b)
    return 1000 * mp.power(g, e)


def band_s(b: int, x: int, field: str) -> mp.mpf:
    """Return a band field as 1000 exp(e 3 ln 10 / 10) (route S)."""
    e = band_exponent(b, x) + {"lower": -1, "centre": 0, "upper": 1}[field] / mp.mpf(2 * b)
    return 1000 * mp.exp(e * 3 * mp.ln(10) / 10)


def band_index_o(b: int, f: mp.mpf) -> int:
    """Return the band that holds f: lower <= f < upper (route O, from the exponent)."""
    t = 10 * b * mp.log10(f / 1000) / 3
    return int(mp.floor(t + mp.mpf(1) / 2)) if b % 2 else int(mp.floor(t))


def band_index_s(b: int, f: mp.mpf) -> int:
    """Return the band that holds f by a search over the band edges (route S)."""
    lo, hi = -(2**31), 2**31 - 1
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if band_o(b, mid, "lower") <= f:
            lo = mid
        else:
            hi = mid - 1
    return lo


def edge_distance(b: int, f: mp.mpf) -> mp.mpf:
    """Return the relative distance of f to the nearest band edge."""
    x = band_index_o(b, f)
    return min(abs(f / band_o(b, x, "lower") - 1), abs(f / band_o(b, x, "upper") - 1))


# ---- weighting -------------------------------------------------------------------------------


def _l_term(x: mp.mpf) -> mp.mpf:
    return 10 * mp.log10(1 + x * x)


def weighting_o(name: str, f: mp.mpf) -> mp.mpf:
    """Return the A, C or Z weighting in dB from the factored form (route O)."""
    if name == "Z":
        return mp.mpf(0)
    f1, f2, f3, f4 = weighting_poles()
    if name == "C":
        return mp.mpf("0.062") - 2 * _l_term(f1 / f) - 2 * _l_term(f / f4)
    return 2 - 2 * _l_term(f1 / f) - _l_term(f2 / f) - _l_term(f3 / f) - 2 * _l_term(f / f4)


def weighting_s(name: str, f: mp.mpf) -> mp.mpf:
    """Return the weighting in dB from the ratio of polynomials (route S)."""
    if name == "Z":
        return mp.mpf(0)
    f1, f2, f3, f4 = weighting_poles()
    ff = f * f
    c_ratio = f4**2 * ff / ((ff + f1**2) * (ff + f4**2))
    if name == "C":
        return 20 * mp.log10(c_ratio) + mp.mpf("0.062")
    a_ratio = c_ratio * ff / (mp.sqrt(ff + f2**2) * mp.sqrt(ff + f3**2))
    return 20 * mp.log10(a_ratio) + 2


# ---- levels ----------------------------------------------------------------------------------


def mean_square(p: list[mp.mpf]) -> mp.mpf:
    """Return the mean of p_i^2."""
    return mp.fsum(v * v for v in p) / len(p)


def equivalent_level_o(p: list[mp.mpf], ref: mp.mpf) -> mp.mpf:
    """Return 10 log10(mean p^2 / ref^2) (route O)."""
    return 10 * _log10(mean_square(p) / ref**2)


def equivalent_level_s(p: list[mp.mpf], ref: mp.mpf) -> mp.mpf:
    """Return 20 log10(rms / ref) (route S)."""
    return 20 * _log10(mp.sqrt(mean_square(p)) / ref)


def exposure_level_o(p: list[mp.mpf], fs: mp.mpf, ref: mp.mpf) -> mp.mpf:
    """Return 10 log10(sum p^2 / fs / ref^2) (route O)."""
    return 10 * _log10(mp.fsum(v * v for v in p) / fs / ref**2)


def exposure_level_s(p: list[mp.mpf], fs: mp.mpf, ref: mp.mpf) -> mp.mpf:
    """Return Leq + 10 log10(n / fs) (route S)."""
    return equivalent_level_s(p, ref) + 10 * mp.log10(len(p) / fs)


def exceedance_o(levels: list[mp.mpf], percent: mp.mpf) -> mp.mpf:
    """Return the level at the nearest rank ceil(percent n / 100), at least 1 (route O)."""
    ordered = sorted(levels, reverse=True)
    rank = max(1, int(mp.ceil(percent * len(levels) / 100)))
    return ordered[rank - 1]


def exceedance_s(levels: list[mp.mpf], percent: mp.mpf) -> mp.mpf:
    """Return the largest level that at least the needed count of levels reach (route S)."""
    need = max(1, int(mp.ceil(percent * len(levels) / 100)))
    return max(v for v in levels if sum(1 for u in levels if u >= v) >= need)


# ---- room ------------------------------------------------------------------------------------

K_REVERB = 24 * mp.ln(10)


def _area_eyring(s: mp.mpf, alpha: mp.mpf, *, log1p: bool) -> mp.mpf:
    if alpha == 1:
        return mp.inf
    return -s * (mp.log1p(-alpha) if log1p else mp.ln(1 - alpha))


def reverb_time(volume: mp.mpf, area: mp.mpf, speed: mp.mpf, m: mp.mpf) -> mp.mpf:
    """Return K V / (c (A + 4 m V)), 0 for an infinite A (route O)."""
    den = area + 4 * m * volume
    if den == 0:
        msg = "no absorption"
        raise no_value(msg)
    if mp.isinf(den):
        return mp.mpf(0)
    return K_REVERB * volume / (speed * den)


def reverb_time_s(volume: mp.mpf, area: mp.mpf, speed: mp.mpf, m: mp.mpf) -> mp.mpf:
    """Return 60 dB over the energy decay rate of the diffuse field (route S)."""
    den = area + 4 * m * volume
    if den == 0:
        msg = "no absorption"
        raise no_value(msg)
    if mp.isinf(den):
        return mp.mpf(0)
    rate_db = 10 / mp.ln(10) * speed * den / (4 * volume)
    return 60 / rate_db


def eyring_area(s: mp.mpf, alpha: mp.mpf, *, log1p: bool) -> mp.mpf:
    """Return the Eyring absorption area -S ln(1 - alpha)."""
    return _area_eyring(s, alpha, log1p=log1p)


# ---- decay and clarity -----------------------------------------------------------------------


def signal_energy(params: list[mp.mpf]) -> list[mp.mpf]:
    """Return g_i = 10^(-6 i / ma) + w 10^(-6 i / mb), i = 0 .. n - 1 (exact h_i^2)."""
    ma, mb, w, n = params
    qa = mp.power(10, -6 / ma)
    qb = mp.power(10, -6 / mb)
    return [qa**i + w * qb**i for i in range(int(n))]


def tail_sums_closed(params: list[mp.mpf]) -> list[mp.mpf]:
    """Return sum_{j >= i} g_j for each i by the geometric series."""
    ma, mb, w, n = params
    n = int(n)
    qa = mp.power(10, -6 / ma)
    qb = mp.power(10, -6 / mb)
    qan, qbn = qa**n, qb**n
    return [(qa**i - qan) / (1 - qa) + w * (qb**i - qbn) / (1 - qb) for i in range(n)]


def tail_sums_direct(params: list[mp.mpf]) -> list[mp.mpf]:
    """Return sum_{j >= i} g_j by a backward sum of the samples."""
    g = signal_energy(params)
    out = [mp.mpf(0)] * len(g)
    acc = mp.mpf(0)
    for i in range(len(g) - 1, -1, -1):
        acc += g[i]
        out[i] = acc
    return out


def edc(tails: list[mp.mpf]) -> list[mp.mpf]:
    """Return the decay curve 10 log10(tail_i / tail_0)."""
    return [10 * mp.log10(t / tails[0]) for t in tails]


def regression_points(curve: list[mp.mpf], start: mp.mpf, end: mp.mpf) -> list[int]:
    """Return the indices with end <= EDC_i <= start; NoValueError as the Rust rule says."""
    if curve[-1] > end:
        msg = "the decay does not reach end_db"
        raise no_value(msg)
    pts = [i for i, d in enumerate(curve) if end <= d <= start]
    if len(pts) < 2:
        msg = "fewer than 2 points"
        raise no_value(msg)
    return pts


def decay_time_o(curve: list[mp.mpf], fs: mp.mpf, start: mp.mpf, end: mp.mpf) -> mp.mpf:
    """Return -60 / slope of the centred least-squares fit (route O)."""
    pts = regression_points(curve, start, end)
    k = len(pts)
    xm = mp.fsum(pts) / k
    dm = mp.fsum(curve[i] for i in pts) / k
    sxy = mp.fsum((i - xm) * (curve[i] - dm) for i in pts)
    sxx = mp.fsum((i - xm) ** 2 for i in pts)
    slope = sxy / sxx
    if slope >= 0:
        msg = "slope not negative"
        raise no_value(msg)
    return -60 / (slope * fs)


def decay_time_s(curve: list[mp.mpf], fs: mp.mpf, start: mp.mpf, end: mp.mpf) -> mp.mpf:
    """Return -60 / slope from the raw normal equations in the time unit (route S)."""
    pts = regression_points(curve, start, end)
    t = [mp.mpf(i) / fs for i in pts]
    y = [curve[i] for i in pts]
    k = len(pts)
    st, sy = mp.fsum(t), mp.fsum(y)
    stt = mp.fsum(v * v for v in t)
    sty = mp.fsum(a * b for a, b in zip(t, y, strict=True))
    slope = (k * sty - st * sy) / (k * stt - st * st)
    if slope >= 0:
        msg = "slope not negative"
        raise no_value(msg)
    return -60 / slope


def early_count(n: int, fs: mp.mpf, te: mp.mpf) -> int:
    """Return the count of early samples: i + 1/2 < te fs."""
    b = te * fs
    return sum(1 for i in range(n) if i + mp.mpf(1) / 2 < b)


def energies_closed(params: list[mp.mpf], fs: mp.mpf, te: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the early and the late energy by the geometric series (route O)."""
    tails = tail_sums_closed(params)
    ne = early_count(int(params[3]), fs, te)
    total = tails[0]
    late = tails[ne] if ne < len(tails) else mp.mpf(0)
    return total - late, late


def energies_direct(params: list[mp.mpf], fs: mp.mpf, te: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the early and the late energy by a direct sum (route S)."""
    g = signal_energy(params)
    ne = early_count(len(g), fs, te)
    return mp.fsum(g[:ne]), mp.fsum(g[ne:])


def clarity_from(early: mp.mpf, late: mp.mpf) -> mp.mpf:
    """Return 10 log10(early / late)."""
    if early == 0 or late == 0:
        msg = "no early or no late energy"
        raise no_value(msg)
    return 10 * mp.log10(early / late)


def centre_time_o(params: list[mp.mpf], fs: mp.mpf) -> mp.mpf:
    """Return sum i g_i / (fs sum g_i) with the closed form of sum i q^i (route O)."""
    ma, mb, w, n = params
    n = int(n)

    def first_moment(q: mp.mpf) -> mp.mpf:
        return q * (1 - n * q ** (n - 1) + (n - 1) * q**n) / (1 - q) ** 2

    qa = mp.power(10, -6 / ma)
    qb = mp.power(10, -6 / mb)
    s1 = first_moment(qa) + w * first_moment(qb)
    return s1 / (fs * tail_sums_closed(params)[0])


def centre_time_s(params: list[mp.mpf], fs: mp.mpf) -> mp.mpf:
    """Return sum i g_i / (fs sum g_i) by direct sums (route S)."""
    g = signal_energy(params)
    return mp.fsum(i * v for i, v in enumerate(g)) / (fs * mp.fsum(g))


# ---- partition -------------------------------------------------------------------------------


def mass_law_a(m: mp.mpf, f: mp.mpf, z: mp.mpf) -> mp.mpf:
    """Return a = pi f m / Z."""
    return mp.pi * f * m / z


def mass_law_normal_o(m: mp.mpf, f: mp.mpf, z: mp.mpf) -> mp.mpf:
    """Return 10 log10(1 + a^2) (route O)."""
    a = mass_law_a(m, f, z)
    return 10 * mp.log10(1 + a * a)


def mass_law_normal_s(m: mp.mpf, f: mp.mpf, z: mp.mpf) -> mp.mpf:
    """Return -10 log10 |t|^2 with the complex transmission 1 / (1 + j a) (route S)."""
    a = mass_law_a(m, f, z)
    return -10 * mp.log10(abs(1 / (1 + 1j * a)) ** 2)


def mass_law_diffuse_o(m: mp.mpf, f: mp.mpf, z: mp.mpf, theta: mp.mpf) -> mp.mpf:
    """Return -10 log10(tau) with the closed form of the angle average (route O)."""
    a = mass_law_a(m, f, z)
    c, s = mp.cos(theta), mp.sin(theta)
    tau = mp.ln((1 + a * a) / (1 + a * a * c * c)) / (a * a * s * s)
    return -10 * mp.log10(tau)


def mass_law_diffuse_s(m: mp.mpf, f: mp.mpf, z: mp.mpf, theta: mp.mpf) -> mp.mpf:
    """Return -10 log10(tau) with tau the quadrature of the angle average (route S)."""
    a = mass_law_a(m, f, z)
    # Split the interval at the peak of the integrand near pi / 2 (its width is about 1 / a).
    half = mp.pi / 2
    marks = [half - w / a for w in (mp.mpf(1000), mp.mpf(10), mp.mpf(1)) if w / a < half]
    points = sorted({mp.mpf(0), theta, *(x for x in [*marks, half] if 0 < x < theta)})
    num = mp.quad(lambda t: mp.sin(t) * mp.cos(t) / (1 + (a * mp.cos(t)) ** 2), points)
    return -10 * mp.log10(num / (mp.sin(theta) ** 2 / 2))


def critical_frequency_o(
    c: mp.mpf, h: mp.mpf, e: mp.mpf, rho: mp.mpf, nu: mp.mpf,
) -> mp.mpf:
    """Return (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E) (route O)."""
    return c * c / (2 * mp.pi * h) * mp.sqrt(12 * rho * (1 - nu * nu) / e)


def critical_frequency_s(
    c: mp.mpf, h: mp.mpf, e: mp.mpf, rho: mp.mpf, nu: mp.mpf,
) -> mp.mpf:
    """Return the frequency where the bending wave speed (B w^2 / m)^(1/4) is c (route S)."""
    bending = e * h**3 / (12 * (1 - nu * nu))
    mass = rho * h
    def gap(log_w: mp.mpf) -> mp.mpf:
        return mp.ln(bending / mass) / 4 + log_w / 2 - mp.ln(c)

    omega = mp.exp(mp.findroot(gap, mp.ln(c / h)))
    return omega / (2 * mp.pi)


# ---- route X helpers -------------------------------------------------------------------------


def package(name: str) -> types.ModuleType:
    """Import a module of the package acoustics 0.2.6.

    The package imports the name sph_harm from scipy.special, which scipy 1.18 no longer
    has; the shim below sets that name (to sph_harm_y) before the import. No function of
    acoustics that this oracle calls uses it.
    """
    special = importlib.import_module("scipy.special")
    if not hasattr(special, "sph_harm"):
        special.sph_harm = special.sph_harm_y
    return importlib.import_module(name)


def x_value(fname: str, variant: str, args: list[float]) -> float | None:
    """Return the route X value of one row, or None where route X has no value."""
    fn = ROUTE_X.get(fname)
    if fn is None:
        return None
    with np.errstate(all="ignore"):
        return fn(variant, args)


def _x_db(fname: str) -> Callable[[str, list[float]], float | None]:
    def run(_variant: str, a: list[float]) -> float | None:
        dec = package("acoustics.decibel")
        if fname == "db_sum":
            return float(dec.dbsum(np.array(a)))
        if fname == "db_mean":
            return float(dec.dbmean(np.array(a)))
        return float(dec.dbsub(a[0], a[1]))

    return run


def _x_numpy(fname: str) -> Callable[[str, list[float]], float | None]:
    def run(variant: str, a: list[float]) -> float | None:
        v = np.array(a, dtype=np.float64)
        with np.errstate(all="ignore"):
            result = NUMPY_FORMS[fname](variant, v)
        return float(result)

    return run


def _x_bands(variant: str, a: list[float]) -> float | None:
    std = package("acoustics.standards.iec_61260_1_2014")
    b, x = int(a[0]), int(a[1])
    centre = float(std.exact_center_frequency(np.array([x]), b)[0])
    if variant == "centre":
        return centre
    if variant == "lower":
        return float(std.lower_frequency(centre, b))
    return float(std.upper_frequency(centre, b))


def _x_band_index(_variant: str, a: list[float]) -> float | None:
    std = package("acoustics.standards.iec_61260_1_2014")
    return float(std.index_of_frequency(a[1], int(a[0])))


def _x_weighting(name: str) -> Callable[[str, list[float]], float | None]:
    def run(variant: str, a: list[float]) -> float | None:
        std = package("acoustics.standards.iec_61672_1_2013")
        w = variant if name == "frequency_weighting" else name
        funcs = {"A": std.weighting_function_a, "C": std.weighting_function_c,
                 "Z": std.weighting_function_z}
        return float(np.asarray(funcs[w](np.array([a[-1]])))[0])

    return run


def _x_room(fname: str) -> Callable[[str, list[float]], float | None]:
    def run(_variant: str, a: list[float]) -> float | None:
        room = package("acoustics.room")
        if a[-1] != 0:
            return None
        if fname == "sabine_reverberation_time":
            return float(room.t60_sabine(np.array([a[1]]), np.array([1.0]), a[0], a[2]))
        if fname == "eyring_reverberation_time":
            if a[2] >= 1:
                return None
            return float(room.t60_eyring(np.array([a[1]]), np.array([a[2]]), a[0], a[3]))
        n = (len(a) - 3) // 2
        if max(a[1 + n : 1 + 2 * n]) >= 1:
            return None
        s, al = np.array(a[1 : 1 + n]), np.array(a[1 + n : 1 + 2 * n])
        return float(np.asarray(room.t60_millington(s, al, a[0], a[-2])).ravel()[0])

    return run


def _np_sabine_area(_variant: str, v: np.ndarray) -> np.floating:
    n = len(v) // 2
    return np.sum(v[:n] * v[n:])


def _np_mean_alpha(_variant: str, v: np.ndarray) -> np.floating:
    n = len(v) // 2
    return np.sum(v[:n] * v[n:]) / np.sum(v[:n])


NUMPY_FORMS: dict[str, Callable[[str, np.ndarray], np.floating]] = {
    "db_from_power_ratio": lambda _w, v: 10 * np.log10(v[0]),
    "db_from_amplitude_ratio": lambda _w, v: 20 * np.log10(v[0]),
    "power_ratio_from_db": lambda _w, v: 10 ** (v[0] / 10),
    "amplitude_ratio_from_db": lambda _w, v: 10 ** (v[0] / 20),
    "speed_of_sound_air": lambda _w, v: np.sqrt(1.4 * 8.314462618 * v[0] / 0.0289645),
    "air_density": lambda _w, v: v[1] * 0.0289645 / (8.314462618 * v[0]),
    "characteristic_impedance_air": lambda _w, v: v[1]
    * np.sqrt(1.4 * 0.0289645 / (8.314462618 * v[0])),
    "wavelength": lambda _w, v: v[0] / v[1],
    "equivalent_level": lambda _w, v: 10 * np.log10(np.mean(v[:-1] ** 2) / v[-1] ** 2),
    "exposure_level": lambda _w, v: 10 * np.log10(np.sum(v[:-2] ** 2) / v[-2] / v[-1] ** 2),
    "exposure_level_from_leq": lambda _w, v: v[0] + 10 * np.log10(v[1]),
    "absorption_area": _np_sabine_area,
    "mean_absorption_coefficient": _np_mean_alpha,
    "mass_law_normal": lambda _w, v: 10 * np.log10(1 + (np.pi * v[1] * v[0] / v[2]) ** 2),
    "critical_frequency": lambda _w, v: v[0] ** 2
    / (2 * np.pi * v[1])
    * np.sqrt(12 * v[3] * (1 - v[4] ** 2) / v[2]),
}

ROUTE_X: dict[str, Callable[[str, list[float]], float | None]] = {
    **{name: _x_numpy(name) for name in NUMPY_FORMS},
    "db_sum": _x_db("db_sum"),
    "db_mean": _x_db("db_mean"),
    "db_difference": _x_db("db_difference"),
    "exact_centre_frequency": lambda _w, a: _x_bands("centre", a),
    "band_edges": _x_bands,
    "band_index": _x_band_index,
    "a_weighting": _x_weighting("A"),
    "c_weighting": _x_weighting("C"),
    "frequency_weighting": _x_weighting("frequency_weighting"),
    "sabine_reverberation_time": _x_room("sabine_reverberation_time"),
    "eyring_reverberation_time": _x_room("eyring_reverberation_time"),
    "millington_reverberation_time": _x_room("millington_reverberation_time"),
}
