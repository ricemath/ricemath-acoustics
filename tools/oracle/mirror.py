"""Float mirror of the methods of ricemath-acoustics, in numpy float64 and float32.

Each function repeats the method that the crate (seed functions) or the stub module doc (row
functions) states, operation by operation, in the type of the fixture file. The generator
measures the error of the mirror against the oracle and sets the tolerance factor k of each
row from it. The mirror is not code under test and no fixture value comes from it.
"""

import math
from collections.abc import Callable

import numpy as np

F1, F2, F3, F4 = 20.598997057568145, 107.65264864304628, 737.8622307362899, 12194.21714799801
K_REVERB = 55.262042231857095
K_C, K_RHO, K_Z = 401.87980683940685, 0.0034836286276992436, 0.004877080078778941
TINY = {np.float32: float(np.finfo(np.float32).tiny), np.float64: float(np.finfo(np.float64).tiny)}

Scalar = np.floating
Method = Callable[[type, str, list[Scalar]], Scalar]


def _exp10(d: type, x: Scalar) -> Scalar:
    return d(10) ** x


def _db_from_ratio(factor: int) -> Method:
    def run(d: type, _v: str, a: list[Scalar]) -> Scalar:
        return d(factor) * np.log10(a[0])

    return run


def _ratio_from_db(factor: int) -> Method:
    def run(d: type, _v: str, a: list[Scalar]) -> Scalar:
        return _exp10(d, a[0] / d(factor))

    return run


def _relative_sum(d: type, levels: list[Scalar]) -> tuple[Scalar, Scalar, Scalar]:
    m = max(levels)
    s, n = d(0), d(0)
    for v in levels:
        s = s + _exp10(d, (v - m) / d(10))
        n = n + d(1)
    return m, s, n


def _db_sum(d: type, _v: str, a: list[Scalar]) -> Scalar:
    m, s, _ = _relative_sum(d, a)
    return m + d(10) * np.log10(s)


def _db_mean(d: type, _v: str, a: list[Scalar]) -> Scalar:
    m = max(a)
    e, n = d(0), d(0)
    for v in a:
        e = e + np.expm1(((v - m) * d(math.log(10))) / d(10))
        n = n + d(1)
    return m + (d(10) / d(math.log(10))) * np.log1p(e / n)


def _db_difference(d: type, _v: str, a: list[Scalar]) -> Scalar:
    t, b = a
    diff = t - b
    r = -np.expm1(-(diff * d(math.log(10))) / d(10))
    return t + d(10) * np.log10(r)


def _air(kind: str) -> Method:
    def run(d: type, _v: str, a: list[Scalar]) -> Scalar:
        if kind == "speed":
            return np.sqrt(d(K_C) * a[0])
        if kind == "density":
            return a[1] * d(K_RHO) / a[0]
        if kind == "impedance":
            return a[1] * np.sqrt(d(K_Z) / a[0])
        return a[0] / a[1]

    return run


def _band_p_h(d: type, b: int, x: int) -> tuple[Scalar, Scalar]:
    bf, xf = d(b), d(x)
    p = d(3) * xf / (d(10) * bf) if b % 2 else d(3) * (d(2) * xf + d(1)) / (d(20) * bf)
    return p, d(3) / (d(20) * bf)


def band_fields(d: type, b: int, x: int) -> dict[str, Scalar]:
    """Return lower, centre and upper of band x of 1/b octave by the stated method."""
    p, h = _band_p_h(d, b, x)
    return {
        "lower": d(1000) * _exp10(d, p - h),
        "centre": d(1000) * _exp10(d, p),
        "upper": d(1000) * _exp10(d, p + h),
    }


def _band(field: str | None) -> Method:
    def run(d: type, v: str, a: list[Scalar]) -> Scalar:
        return band_fields(d, int(a[0]), int(a[1]))[field or v]

    return run


def _band_index(d: type, _v: str, a: list[Scalar]) -> Scalar:
    b, f = int(a[0]), a[1]
    t = ((d(10) * d(b)) / d(3)) * np.log10(f / d(1000))
    x0 = math.floor(float(t + d(0.5))) if b % 2 else math.floor(float(t))
    edges = band_fields(d, b, x0)
    if f < edges["lower"]:
        x0 -= 1
    elif f >= edges["upper"]:
        x0 += 1
    return d(x0)


def _l_term(d: type, x: Scalar) -> Scalar:
    k = d(10) / d(math.log(10))
    if x <= d(1):
        return k * np.log1p(x * x)
    y = d(1) / x
    return d(20) * np.log10(x) + k * np.log1p(y * y)


def weighting(d: type, name: str, f: Scalar) -> Scalar:
    """Return the A, C or Z weighting by the stated method."""
    if name == "Z":
        return d(0)
    l1 = _l_term(d, d(F1) / f)
    l4 = _l_term(d, f / d(F4))
    if name == "C":
        return (d(0.062) - d(2) * l1) - d(2) * l4
    l2 = _l_term(d, d(F2) / f)
    l3 = _l_term(d, d(F3) / f)
    return (((d(2) - d(2) * l1) - l2) - l3) - d(2) * l4


def _weighting(name: str | None) -> Method:
    def run(d: type, v: str, a: list[Scalar]) -> Scalar:
        return weighting(d, name or v, a[0])

    return run


def _scaled_square_sum(d: type, p: list[Scalar]) -> tuple[Scalar, Scalar, Scalar]:
    m = max(abs(v) for v in p)
    s, n = d(0), d(0)
    for v in p:
        s = s + (v / m) * (v / m)
        n = n + d(1)
    return m, s, n


def _equivalent_level(d: type, _v: str, a: list[Scalar]) -> Scalar:
    m, s, n = _scaled_square_sum(d, a[:-1])
    return d(20) * np.log10(m / a[-1]) + d(10) * np.log10(s / n)


def _exposure_level(d: type, _v: str, a: list[Scalar]) -> Scalar:
    m, s, _ = _scaled_square_sum(d, a[:-2])
    return d(20) * np.log10(m / a[-1]) + d(10) * np.log10(s / a[-2])


def _exposure_from_leq(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return a[0] + d(10) * np.log10(a[1])


def _exceedance(d: type, _v: str, a: list[Scalar]) -> Scalar:
    levels = sorted(a[:-1], reverse=True)
    n = d(len(levels))
    r, idx = d(1), 1
    while r * d(100) < a[-1] * n:
        r = r + d(1)
        idx += 1
    return levels[idx - 1]


def _area_sum(d: type, s: list[Scalar], al: list[Scalar], *, eyring: bool) -> Scalar:
    acc = d(0)
    for si, ai in zip(s, al, strict=True):
        acc = acc + (-si * np.log1p(-ai) if eyring else si * ai)
    return acc


def _reverb(d: type, volume: Scalar, area: Scalar, speed: Scalar, m: Scalar) -> Scalar:
    air = (d(4) * m) * volume
    return (d(K_REVERB) * volume) / (speed * (area + air))


def _room(kind: str) -> Method:
    def run(d: type, _v: str, a: list[Scalar]) -> Scalar:
        with np.errstate(divide="ignore"):
            if kind in {"area", "mean"}:
                n = len(a) // 2
                area = _area_sum(d, a[:n], a[n:], eyring=False)
                if kind == "area":
                    return area
                return area / _area_sum(d, a[:n], [d(1)] * n, eyring=False)
            if kind == "sabine":
                return _reverb(d, a[0], a[1], a[2], a[3])
            if kind == "eyring":
                return _reverb(d, a[0], -a[1] * np.log1p(-a[2]), a[3], a[4])
            n = (len(a) - 3) // 2
            area = _area_sum(d, a[1 : 1 + n], a[1 + n : 1 + 2 * n], eyring=True)
            return _reverb(d, a[0], area, a[-2], a[-1])

    return run


def signal(d: type, params: list[float]) -> list[Scalar]:
    """Return the test signal h_i = sqrt(10^(-6 i / ma) + w 10^(-6 i / mb)) rounded to d."""
    ma, mb, w, n = (float(v) for v in params)
    out = []
    for i in range(int(n)):
        g = 10.0 ** (-6.0 * i / ma) + w * 10.0 ** (-6.0 * i / mb)
        out.append(d(math.sqrt(g)))
    return out


def _kahan(_d: type) -> Callable[[Scalar, Scalar, Scalar], tuple[Scalar, Scalar]]:
    def add(s: Scalar, c: Scalar, v: Scalar) -> tuple[Scalar, Scalar]:
        y = v - c
        t = s + y
        return t, (t - s) - y

    return add


def decay_curve(d: type, h: list[Scalar]) -> list[Scalar]:
    """Return the decay curve by the stated method (backward Kahan sum, then 10 log10)."""
    m = max(abs(v) for v in h)
    add = _kahan(d)
    s, c = d(0), d(0)
    out = [d(0)] * len(h)
    for i in range(len(h) - 1, -1, -1):
        g = (h[i] / m) * (h[i] / m)
        s, c = add(s, c, g)
        out[i] = s
    total = out[0]
    with np.errstate(divide="ignore"):
        return [d(10) * np.log10(v / total) for v in out]


def decay_time(d: type, curve: list[Scalar], fs: Scalar, start: Scalar, end: Scalar) -> Scalar:
    """Return -60 / (slope fs) by the stated method (Kahan sums, centred fit)."""
    add = _kahan(d)
    pts = []
    x = d(0)
    for v in curve:
        if end <= v <= start:
            pts.append((x, v))
        x = x + d(1)
    k = d(0)
    sx, cx, sd, cd = d(0), d(0), d(0), d(0)
    for xi, vi in pts:
        sx, cx = add(sx, cx, xi)
        sd, cd = add(sd, cd, vi)
        k = k + d(1)
    xm, dm = sx / k, sd / k
    sxy, cxy, sxx, cxx = d(0), d(0), d(0), d(0)
    for xi, vi in pts:
        sxy, cxy = add(sxy, cxy, (xi - xm) * (vi - dm))
        sxx, cxx = add(sxx, cxx, (xi - xm) * (xi - xm))
    slope = sxy / sxx
    return -d(60) / (slope * fs)


def energies(d: type, h: list[Scalar], fs: Scalar, te: Scalar) -> tuple[Scalar, ...]:
    """Return Ee, El, s0 and s1 by the stated method (Kahan sums in sample order)."""
    add = _kahan(d)
    m = max(abs(v) for v in h)
    b = te * fs
    ee, ce, el, cl, s0, c0, s1, c1 = (d(0),) * 8
    x = d(0)
    for v in h:
        g = (v / m) * (v / m)
        if x + d(0.5) < b:
            ee, ce = add(ee, ce, g)
        else:
            el, cl = add(el, cl, g)
        s0, c0 = add(s0, c0, g)
        s1, c1 = add(s1, c1, x * g)
        x = x + d(1)
    return ee, el, s0, s1


def _signal_method(kind: str) -> Method:
    cache: dict[tuple[type, tuple[float, ...]], tuple[list[Scalar], list[Scalar]]] = {}

    def run(d: type, v: str, a: list[Scalar]) -> Scalar:
        key = (d, tuple(float(z) for z in a[:4]))
        if key not in cache:
            h = signal(d, list(key[1]))
            cache[key] = (h, decay_curve(d, h))
        h, curve = cache[key]
        rest = a[4:]
        if kind == "edc":
            return curve[int(rest[0])]
        if kind == "decay_time":
            start, end = {"EarlyDecay": (0.0, -10.0), "T20": (-5.0, -25.0), "T30": (-5.0, -35.0)}[v]
            return decay_time(d, curve, rest[0], d(start), d(end))
        if kind == "decay_between":
            return decay_time(d, curve, rest[0], rest[1], rest[2])
        ee, el, s0, s1 = energies(d, h, rest[0], rest[1] if len(rest) > 1 else d(1))
        if kind == "clarity":
            return d(10) * np.log10(ee / el)
        if kind == "definition":
            return ee / (ee + el)
        return s1 / (s0 * rest[0])

    return run


def _l_mass(d: type, a: Scalar) -> Scalar:
    return _l_term(d, a)


def _partition(kind: str) -> Method:
    def run(d: type, _v: str, a: list[Scalar]) -> Scalar:
        if kind == "critical":
            c, h, e, rho, nu = a
            w = (d(12) * rho * ((d(1) - nu) * (d(1) + nu))) / e
            return ((c * c) / ((d(2) * d(math.pi)) * h)) * np.sqrt(w)
        aa = ((d(math.pi) * a[1]) * a[0]) / a[2]
        if kind == "normal":
            return _l_mass(d, aa)
        x = aa * np.sin(a[3])
        y = aa * np.cos(a[3])
        q = x * x
        if q < TINY[d]:
            return d(0)
        u = q / (d(1) + y * y)
        tau = np.log1p(u) / q
        return -d(10) * np.log10(tau)

    return run


METHODS: dict[str, Method] = {
    "db_from_power_ratio": _db_from_ratio(10),
    "db_from_amplitude_ratio": _db_from_ratio(20),
    "power_ratio_from_db": _ratio_from_db(10),
    "amplitude_ratio_from_db": _ratio_from_db(20),
    "db_sum": _db_sum,
    "db_mean": _db_mean,
    "db_difference": _db_difference,
    "speed_of_sound_air": _air("speed"),
    "air_density": _air("density"),
    "characteristic_impedance_air": _air("impedance"),
    "wavelength": _air("wavelength"),
    "exact_centre_frequency": _band("centre"),
    "band_edges": _band(None),
    "band_index": _band_index,
    "a_weighting": _weighting("A"),
    "c_weighting": _weighting("C"),
    "frequency_weighting": _weighting(None),
    "equivalent_level": _equivalent_level,
    "exposure_level": _exposure_level,
    "exposure_level_from_leq": _exposure_from_leq,
    "exceedance_level": _exceedance,
    "absorption_area": _room("area"),
    "mean_absorption_coefficient": _room("mean"),
    "sabine_reverberation_time": _room("sabine"),
    "eyring_reverberation_time": _room("eyring"),
    "millington_reverberation_time": _room("millington"),
    "schroeder_decay": _signal_method("edc"),
    "decay_time": _signal_method("decay_time"),
    "decay_time_between": _signal_method("decay_between"),
    "clarity": _signal_method("clarity"),
    "definition": _signal_method("definition"),
    "centre_time": _signal_method("centre_time"),
    "mass_law_normal": _partition("normal"),
    "mass_law_diffuse": _partition("diffuse"),
    "critical_frequency": _partition("critical"),
}


def mirror(fname: str, d: type, variant: str, args: list[float]) -> float:
    """Return the mirror value of one row in the type d, as a float (inf or nan allowed)."""
    with np.errstate(all="ignore"):
        return float(METHODS[fname](d, variant, [d(v) for v in args]))
