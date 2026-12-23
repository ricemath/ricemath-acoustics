"""Reference derivatives of the uncertain forms of air, db and levels, at 50 digits.

The derivatives come from mpmath numerical differentiation of the formulas of the plain
functions (the formulas of spec/air.yaml, spec/db.yaml, spec/noise_dose.yaml). The script does not
read the Rust code. Output: tests/data/uncertain_reference.tsv, one row per function and test
point: name, the inputs, the partial derivatives (all separated by a tab; the numbers of one
group are separated by a comma). Run: python3 -I tools/oracle/uncertain_reference.py
"""

import operator
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50  # 50 decimal digits
MW = mp.mpf("0.01801528")
MA = mp.mpf("0.0289645")
R = mp.mpf("8.314462618")
G = mp.mpf("1.4")


def humid_mass(x: mp.mpf) -> mp.mpf:
    """Molar mass of humid air for the water mole fraction x."""
    return MA + x * (MW - MA)


def humid_gamma(x: mp.mpf) -> mp.mpf:
    """Heat capacity ratio of humid air."""
    return 1 + 2 / (5 + x)


TIME_K = mp.mpf("55.262042231857095")
F1, F2 = mp.mpf("20.598997057568145"), mp.mpf("107.65264864304628")
F3, F4 = mp.mpf("737.8622307362899"), mp.mpf("12194.21714799801")


def level_term(x: mp.mpf) -> mp.mpf:
    """L(x) = 10 log10(1 + x^2), the term of one pole of a weighting curve."""
    return 10 * mp.log10(1 + x * x)


def diffuse_loss(m: mp.mpf, f: mp.mpf, z: mp.mpf, theta: mp.mpf) -> mp.mpf:
    """Diffuse-field mass law: -10 log10 of the mean transmission of angles up to theta."""
    a2 = (mp.pi * f * m / z) ** 2
    tau = mp.log((1 + a2) / (1 + a2 * mp.cos(theta) ** 2)) / (a2 * mp.sin(theta) ** 2)
    return -10 * mp.log10(tau)


def eyring_time(v: mp.mpf, s: mp.mpf, alpha: mp.mpf, c: mp.mpf, att: mp.mpf) -> mp.mpf:
    """Return the Eyring reverberation time."""
    return TIME_K * v / (c * (-s * mp.log(1 - alpha) + 4 * att * v))


def inverse_q(v: mp.mpf, t: mp.mpf, c: mp.mpf, att: mp.mpf) -> mp.mpf:
    """Return the air-corrected absorption term of the inverse room formulas."""
    return TIME_K * v / (c * t) - 4 * att * v


def mode_count(v: mp.mpf, s: mp.mpf, edge: mp.mpf, f: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return the number of modes below f."""
    q = f / c
    return (4 * mp.pi / 3) * v * q**3 + mp.pi * s * q**2 / 4 + edge * q / 8


def modal_density(v: mp.mpf, s: mp.mpf, edge: mp.mpf, f: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return the modal density: the derivative of the mode count for the frequency."""
    q = f / c
    return (4 * mp.pi * v * q**2 + mp.pi * s * q / 2 + edge / 8) / c


FUNCTIONS = {
    "speed_of_sound_air": (lambda t: mp.sqrt(G * R / MA * t), [(293.15,), (250.0,), (330.0,)]),
    "air_density": (lambda t, p: p * MA / R / t, [(293.15, 101325.0), (260.0, 90000.0)]),
    "molar_mass_humid_air": (humid_mass, [(0.01,), (0.5,)]),
    "heat_capacity_ratio_humid_air": (humid_gamma, [(0.01,), (0.5,)]),
    "speed_of_sound_humid_air": (
        lambda t, x: mp.sqrt(humid_gamma(x) * R * t / humid_mass(x)),
        [(293.15, 0.01), (300.0, 0.3)],
    ),
    "humid_air_density": (
        lambda t, p, x: p * humid_mass(x) / (R * t),
        [(293.15, 101325.0, 0.01), (280.0, 95000.0, 0.2)],
    ),
    "characteristic_impedance_air": (
        lambda t, p: p * mp.sqrt(G * MA / R / t),
        [(293.15, 101325.0), (260.0, 90000.0)],
    ),
    "wavelength": (operator.truediv, [(343.0, 1000.0), (1500.0, 20.0)]),
    "db_from_power_ratio": (lambda r: 10 * mp.log10(r), [(100.0,), (0.3,)]),
    "db_from_amplitude_ratio": (lambda r: 20 * mp.log10(r), [(100.0,), (0.3,)]),
    "power_ratio_from_db": (lambda x: mp.power(10, x / 10), [(60.0,), (-12.0,)]),
    "amplitude_ratio_from_db": (lambda x: mp.power(10, x / 20), [(60.0,), (-12.0,)]),
    "db_difference": (
        lambda a, b: 10 * mp.log10(mp.power(10, a / 10) - mp.power(10, b / 10)),
        [(70.0, 60.0), (65.0, 64.0)],
    ),
    "exposure_level_from_leq": (lambda lv, d: lv + 10 * mp.log10(d), [(80.0, 3600.0), (60.0, 2.0)]),
    "allowed_duration": (
        lambda lv, lc, tc, q: tc * mp.power(2, -(lv - lc) / q),
        [(90.0, 85.0, 8.0, 3.0), (100.0, 90.0, 8.0, 5.0)],
    ),
    "dose_to_twa": (
        lambda d, lc, q: lc + q * mp.log(d / 100) / mp.log(2),
        [(100.0, 85.0, 3.0), (50.0, 90.0, 5.0)],
    ),
    "mass_law_normal": (
        lambda m, f, z: 10 * mp.log10(1 + (mp.pi * f * m / z) ** 2),
        [(10.0, 500.0, 413.0), (0.5, 40.0, 413.0), (0.01, 10.0, 413.0)],
    ),
    "mass_law_diffuse": (
        diffuse_loss,
        [(10.0, 500.0, 413.0, 1.3), (0.5, 40.0, 413.0, 0.9), (0.01, 10.0, 413.0, 1.2)],
    ),
    "critical_frequency": (
        lambda c, h, e, rho, nu: c**2 / (2 * mp.pi * h) * mp.sqrt(12 * rho * (1 - nu**2) / e),
        [(343.0, 0.012, 7.0e10, 2500.0, 0.22), (340.0, 0.1, 2.0e10, 2300.0, 0.2)],
    ),
    "sabine_reverberation_time": (
        lambda v, a, c, att: TIME_K * v / (c * (a + 4 * att * v)),
        [(200.0, 40.0, 343.0, 0.001), (5000.0, 300.0, 340.0, 0.0)],
    ),
    "eyring_reverberation_time": (
        eyring_time,
        [(200.0, 190.0, 0.2, 343.0, 0.001), (1000.0, 600.0, 0.5, 340.0, 0.002)],
    ),
    "sabine_absorption_area": (
        inverse_q,
        [(200.0, 0.8, 343.0, 0.001), (1000.0, 2.0, 340.0, 0.0005)],
    ),
    "eyring_mean_coefficient": (
        lambda v, s, t, c, att: 1 - mp.exp(-inverse_q(v, t, c, att) / s),
        [(200.0, 190.0, 0.8, 343.0, 0.001), (1000.0, 600.0, 1.5, 340.0, 0.002)],
    ),
    "room_constant": (lambda a, al: a / (1 - al), [(40.0, 0.2), (10.0, 0.7)]),
    "critical_distance": (lambda q, r: mp.sqrt(q * r / (16 * mp.pi)), [(2.0, 50.0), (1.0, 7.0)]),
    "direct_reverberant_level": (
        lambda lw, q, d, r: lw + 10 * mp.log10(q / (4 * mp.pi * d**2) + 4 / r),
        [(90.0, 2.0, 3.0, 50.0), (80.0, 1.0, 0.5, 20.0), (85.0, 4.0, 10.0, 30.0)],
    ),
    "schroeder_frequency": (
        lambda t, v, c: mp.sqrt(c**3 * t / (4 * mp.log(10) * v)),
        [(0.8, 200.0, 343.0), (2.5, 8000.0, 340.0)],
    ),
    "mode_count": (
        mode_count,
        [(200.0, 190.0, 60.0, 250.0, 343.0), (50.0, 100.0, 40.0, 100.0, 340.0)],
    ),
    "modal_density": (
        modal_density,
        [(200.0, 190.0, 60.0, 250.0, 343.0), (50.0, 100.0, 40.0, 100.0, 340.0)],
    ),
    "mean_free_path": (lambda v, s: 4 * v / s, [(200.0, 190.0), (30.0, 60.0)]),
    "a_weighting": (
        lambda f: (
            2
            - 2 * level_term(F1 / f)
            - level_term(F2 / f)
            - level_term(F3 / f)
            - 2 * level_term(f / F4)
        ),
        [(1000.0,), (50.0,), (8000.0,), (20000.0,)],
    ),
    "c_weighting": (
        lambda f: mp.mpf("0.062") - 2 * level_term(F1 / f) - 2 * level_term(f / F4),
        [(1000.0,), (50.0,), (8000.0,)],
    ),
}


def main() -> None:
    """Write tests/data/uncertain_reference.tsv."""
    rows = []
    for name, (func, points) in FUNCTIONS.items():
        for point in points:
            x = [mp.mpf(v) for v in point]
            grad = []
            for i in range(len(x)):
                orders = [1 if j == i else 0 for j in range(len(x))]
                grad.append(mp.diff(func, tuple(x), tuple(orders)))
            rows.append(
                "\t".join(
                    [
                        name,
                        ",".join(repr(v) for v in point),
                        ",".join(str(mp.nstr(g, 40)) for g in grad),
                    ]
                )
            )
    root = Path(__file__).resolve().parent.parent.parent
    out = root / "tests" / "data" / "uncertain_reference.tsv"
    header = "# name\tinputs\tpartial derivatives (mpmath, 50 digits)\n"
    out.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
