"""Generate the plain API scope table and seam calculations with mpmath at 50 digits."""

import importlib.util
import re
from collections.abc import Callable
from pathlib import Path

import mpmath as mp

# The context constructs mp.mpf dynamically; annotate its concrete base type.
from mpmath.ctx_mp_python import _mpf as mpf

ROOT = Path(__file__).resolve().parents[2]

LIMITS = {
    "speed_of_sound_air": "temperature > 0 K",
    "air_density": "temperature > 0 K; pressure > 0 Pa",
    "characteristic_impedance_air": "temperature > 0 K; pressure > 0 Pa",
    "wavelength": "speed > 0; frequency > 0",
    "molar_mass_humid_air": "vapour_fraction in [0,1]",
    "heat_capacity_ratio_humid_air": "vapour_fraction in [0,1]",
    "speed_of_sound_humid_air": "temperature > 0 K; vapour_fraction in [0,1]",
    "humid_air_density": "temperature > 0 K; pressure > 0 Pa; vapour_fraction in [0,1]",
    "db_from_power_ratio": "ratio >= 0; zero produces NoValue",
    "db_from_amplitude_ratio": "ratio >= 0; zero produces NoValue",
    "power_ratio_from_db": "finite level; finite output (underflow to zero is accepted)",
    "amplitude_ratio_from_db": "finite level; finite output (underflow to zero is accepted)",
    "db_difference": "finite total > finite background; computed difference > 0",
    "exposure_level_from_leq": "finite leq; duration > 0",
    "allowed_duration": (
        "finite level and criterion_level; criterion_duration, exchange_rate > 0; output > 0"
    ),
    "dose_to_twa": "dose >= 0 (zero gives NoValue); finite criterion_level; exchange_rate > 0",
    "mass_law_normal": (
        "surface_mass, frequency, impedance > 0; finite a = pi frequency surface_mass / impedance"
    ),
    "mass_law_diffuse": (
        "surface_mass, frequency, impedance > 0; 0 < limit_angle <= T::PI/2; finite a and q"
    ),
    "critical_frequency": "speed, thickness, young_modulus, density > 0; poisson_ratio in [0,1)",
    "sabine_reverberation_time": (
        "volume, speed > 0; absorption_area, attenuation >= 0; denominator > 0"
    ),
    "eyring_reverberation_time": (
        "volume, surface_area, speed > 0; mean_coefficient in [0,1]; "
        "attenuation >= 0; denominator > 0"
    ),
    "sabine_absorption_area": "volume, reverberation_time, speed > 0; attenuation >= 0; q >= 0",
    "eyring_mean_coefficient": (
        "volume, surface_area, reverberation_time, speed > 0; attenuation >= 0; q >= 0"
    ),
    "room_constant": "absorption_area > 0; mean_coefficient in [0,1)",
    "critical_distance": "directivity, room_constant > 0",
    "direct_reverberant_level": (
        "power_level, directivity, distance, room_constant > 0 (including power_level)"
    ),
    "schroeder_frequency": "reverberation_time, volume, speed > 0",
    "mode_count": "volume, area, edge_length, speed > 0; frequency >= 0",
    "modal_density": "volume, area, edge_length, speed > 0; frequency >= 0",
    "mean_free_path": "volume, area > 0",
    "a_weighting": "frequency > 0 Hz; intermediate pole/frequency finite",
    "c_weighting": "frequency > 0 Hz; intermediate pole/frequency finite",
    "frequency_weighting": "frequency > 0 Hz; A/C limits as above; Z exactly zero",
}

SEAMS = {
    "a_weighting": "W: f1, f2, f3, f4 (stable-form switches)",
    "c_weighting": "W: f1, f4 (stable-form switches)",
    "frequency_weighting": "W for A/C; discrete enum selects formula; Z has no seam",
    "mass_law_normal": "N: a = 1 (stable-form switch)",
    "mass_law_diffuse": "D: q = MIN_POSITIVE (zero clamp); limit_angle endpoint is one-sided",
    "direct_reverberant_level": "R: direct = diffuse (max/min ordering)",
    "schroeder_frequency": "F: raw result nonfinite or <= 0 (logarithmic fallback)",
    "eyring_reverberation_time": (
        "B: mean_coefficient = 1 endpoint, value 0, left slope -infinity; no valid right side"
    ),
    "sabine_absorption_area": "B: q = 0 is an error boundary, not a clamp; no valid q < 0 side",
    "calibration_level_u": "calibration > 0; calibration_u >= 0",
    "eyring_mean_coefficient": "B: q = 0 is an error boundary, not a clamp; no valid q < 0 side",
}


def scope_rows() -> list[str]:
    """Read source declarations and assign every public function its scope and limits."""
    pins = (ROOT / "tests/data/plain_api.txt").read_text().splitlines()
    rows = []
    for line in pins:
        if not line.startswith("rust/"):
            continue
        key, signature = line.split("\t")
        _, module, name = key.split("/")
        path = {"Float": "float", "DecayRange": "types"}.get(module, module)
        if name == "batch_kernel":
            path = "batch/kernel"
        elif name == "force_scalar_for_current_thread":
            path = "simd/mod"
        source = ROOT / f"src/{path}.rs"
        loc = next(
            i
            for i, text in enumerate(source.read_text().splitlines(), 1)
            if re.match(rf"\s*(?:pub )?fn {name}\b", text)
        )
        link = f"[source](../src/{path}.rs#L{loc})"
        if name in LIMITS and module not in {"Float", "DecayRange", "batch"}:
            decision = "in scope"
            limits = LIMITS[name]
            seam = SEAMS.get(name, "none in valid interior; smooth formula")
        else:
            reason = "arrays or slices (including fixed arrays and output buffers)"
            if module in {"Float", "DecayRange"}:
                reason = "helper; numeric trait or exact enum lookup"
            elif module == "batch":
                reason = "batch/SIMD function or dispatch helper"
            elif name in {"exact_centre_frequency", "band_edges"}:
                reason = "exact integer inputs; no uncertain real input"
            elif name in {"band_index", "highest_band_index"}:
                reason = "integer output; discrete band membership"
            else:
                assert "[" in signature, f"unclassified scalar {name}"
            decision, limits, seam = f"out: {reason}", "not applicable", "not applicable"
        rows.append(f"| `{module}::{name}` | {decision} | {limits} | {seam}; {link} |")
    return [*rows, *module_rows("recording"), *module_rows("loudness"), *module_rows("whole_task")]


def module_rows(module: str) -> list[str]:
    """Return the scope rows of the functions of a module (read from its source)."""
    lines = (ROOT / f"src/{module}.rs").read_text().splitlines()
    rows = []
    for loc, text in enumerate(lines, 1):
        match = re.match(r"\s*pub fn (\w+)", text)
        if not match:
            continue
        name = match.group(1)
        if module == "whole_task" and name.endswith("_u"):
            continue
        if name in LIMITS:
            decision, limits = "in scope", LIMITS[name]
            seam = "none in valid interior; smooth formula"
        else:
            reason = "arrays or slices (including fixed arrays and output buffers)"
            if name == "loudness_from_power":
                reason = "Rust only (`loudness_from_power_u`); the other languages are later rows"
            elif module == "whole_task":
                reason = (
                    "not in scope for the C forms: the result is a record; "
                    "each part has its own form for uncertain numbers"
                )
            elif name in {"highest_band_index", "segment_length"}:
                reason = "integer output; discrete band membership"
            decision, limits, seam = f"out: {reason}", "not applicable", "not applicable"
        link = f"[source](../src/{module}.rs#L{loc})"
        rows.append(f"| `{module}::{name}` | {decision} | {limits} | {seam}; {link} |")
    return rows


def fmt(value: mpf) -> str:
    """Print calculated values without implying more precision than the model has."""
    text = mp.nstr(value, 14)
    assert isinstance(text, str)
    return text


def seam_row(
    label: str,
    point: mpf,
    left: Callable[[mpf], mpf],
    right: Callable[[mpf], mpf],
) -> str:
    """Calculate branch values and derivatives at the same join, avoiding finite differences."""
    step = right(point) - left(point)
    # Differentiate in a dimensionless coordinate near one: adding an absolute
    # differentiation step to a 1e205 coordinate would lose the perturbation.
    slopes = (
        mp.diff(lambda u: left(point * u), mp.mpf(1)) / point,
        mp.diff(lambda u: right(point * u), mp.mpf(1)) / point,
    )
    assert abs(slopes[0] - slopes[1]) < mp.mpf("1e-45") * max(1, abs(slopes[0]))
    # A roundoff residual at 50 decimal digits is not a physical step.
    if abs(step) < mp.mpf("1e-45") * max(1, abs(left(point)), abs(right(point))):
        step = mp.mpf(0)
    assert abs(step) <= mp.mpf("0.0001")
    return (
        f"| {label} | {fmt(point)} | {fmt(step)} | {fmt(slopes[0])} | "
        f"{fmt(slopes[1])} | corner (smooth) |"
    )


def weighting_rows() -> list[str]:
    """Use the implementation's published decimal poles and both algebraic L forms."""
    text = (ROOT / "src/weighting.rs").read_text()
    poles = [mp.mpf(s.replace("_", "")) for s in re.findall(r"const F\d: f64 = ([\d_.]+);", text)]
    k = 10 / mp.log(10)

    def low(x: mpf) -> mpf:
        return k * mp.log1p(mp.fmul(x, x))

    def high(x: mpf) -> mpf:
        return 20 * mp.log10(x) + k * mp.log1p(1 / mp.fmul(x, x))

    def curve(f: mpf, variant: str, switch: int, side: str) -> mpf:
        total = mp.mpf("2" if variant == "A" else "0.062")
        for i, pole in enumerate(poles):
            if variant == "C" and i in {1, 2}:
                continue
            x = f / pole if i == 3 else pole / f
            form = low if x <= 1 else high
            if i == switch:
                form = (
                    (low if side == "left" else high)
                    if i == 3
                    else (high if side == "left" else low)
                )
            total -= mp.fmul(2 if i in {0, 3} else 1, form(x))
        return total

    rows = []
    for variant in ("A", "C"):
        for i, pole in enumerate(poles):
            if variant == "C" and i in {1, 2}:
                continue
            # Bind loop variables; seam_row evaluates these before the next iteration.
            rows.append(
                seam_row(
                    f"W {variant}, f{i + 1}; dB/Hz",
                    pole,
                    lambda f, variant=variant, i=i: curve(f, variant, i, "left"),
                    lambda f, variant=variant, i=i: curve(f, variant, i, "right"),
                )
            )
    return rows


def numeric_rows() -> list[str]:
    """Evaluate all two-sided joins; error boundaries have no numeric opposite side."""
    k = 10 / mp.log(10)
    rows = weighting_rows()
    rows.append(
        seam_row(
            "N; dB per a",
            mp.mpf(1),
            lambda a: k * mp.log1p(mp.fmul(a, a)),
            lambda a: 20 * mp.log10(a) + k * mp.log1p(1 / mp.fmul(a, a)),
        )
    )
    r, q = mp.mpf(50), mp.mpf(2)
    distance = mp.sqrt(q * r / (16 * mp.pi))

    def direct(d: mpf) -> mpf:
        return mp.log(q / (4 * mp.pi * d * d))

    diffuse = mp.log(4 / r)
    rows.append(
        seam_row(
            "R; dB/m, Q=2, R=50, Lw=90",
            distance,
            lambda d: 90 + k * (direct(d) + mp.log1p(mp.exp(diffuse - direct(d)))),
            lambda d: 90 + k * (diffuse + mp.log1p(mp.exp(direct(d) - diffuse))),
        )
    )
    for precision, exponent, mantissa in (("f32", 127, 24), ("f64", 1023, 53)):
        maximum = (2 - mp.power(2, 1 - mantissa)) * mp.power(2, exponent)
        speed = mp.power(maximum, mp.mpf(2) / 3)
        rows.append(
            seam_row(
                f"F {precision}; dHz/dspeed, T=V=1",
                speed,
                lambda c: c * mp.sqrt(c) / (2 * mp.sqrt(mp.log(10))),
                lambda c: mp.exp((3 * mp.log(c) - mp.log(4 * mp.log(10))) / 2),
            )
        )
    return rows


def clamp_rows() -> list[str]:
    """Calculate the tiny clamp step without losing it to subtraction from one."""
    k, angle = 10 / mp.log(10), mp.mpf("1.2")
    cot2 = (mp.cos(angle) / mp.sin(angle)) ** 2
    rows = []
    for precision, exponent in (("f32", -126), ("f64", -1022)):
        q = mp.power(2, exponent)
        # This series has relative remainder O(q^2), far below 50-digit precision.
        step = k * q * (cot2 + mp.mpf("0.5"))
        slope = k * (cot2 + mp.mpf("0.5"))
        assert step <= mp.mpf("0.0001")
        rows.append(
            f"| D {precision}; dB per q, theta=1.2 rad | {fmt(q)} | {fmt(step)} | "
            f"0 | {fmt(slope)} | corner |"
        )
    for precision, exponent in (("f32", -126), ("f64", -1022)):
        q = mp.power(2, exponent)
        # At fixed a=1, theta=asin(sqrt(q)); the right loss tends to k*ln(2).
        step = k * mp.log(2) - k * q / 4
        slope = -k / 4
        assert step > mp.mpf("0.0001")
        rows.append(
            f"| D {precision}; dB per q, a=1, theta=asin(sqrt(q)) | {fmt(q)} | "
            f"{fmt(step)} | 0 | {fmt(slope)} | jump |"
        )
    return rows


def main() -> None:
    """Write the reproducible documentation using the repository's existing page furniture."""
    spec = importlib.util.spec_from_file_location("pages", ROOT / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        msg = "cannot load the repository page checker"
        raise ImportError(msg)
    pages = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(pages)
    rows = scope_rows()
    doc = f"""# Uncertainty scope of the plain Rust API

{pages.LANGUAGES}

The plain functions keep their signatures and results. This table identifies where a future
uncertain-number call can use a scalar relation and where it needs a different design.
An uncertain input must stay inside the valid domain; a distribution that crosses an error
boundary needs a policy before a scalar uncertainty calculation can be used.

## Release notes

- Added a plain API compatibility baseline and the scalar uncertainty scope survey.

## Technical notes

Generated by `python3 tools/oracle/gen_uncertainty_scope.py`, using mpmath {mp.__version__}
at 50 decimal digits. Source links identify the implementation inspected. No external source
text was used. Regenerate the API pins first with `python3 tools/oracle/gen_plain_api.py`.
`tests/plain_api_unchanged.rs::uncertainty_table_covers_every_public_function` checks coverage
against the source inventory, including the numeric trait, enum method and batch helpers.
Root re-exports refer to the same functions and are not duplicate rows. The C API has the
same scalar models; its signatures, including detail parameters, are pinned separately.

Every real input must be finite. Unless a row specifies otherwise, a nonfinite computed
result is `NoValue`; a finite zero from underflow is accepted. Intermediate overflow can
fail even when the mathematical result is finite. The bounds describe accepted inputs,
not a promise of usable uncertainty propagation at the representable extremes.

| Function | Decision | Input limits | Seams and implementation |
| --- | --- | --- | --- |
{chr(10).join(rows)}

## Interpreting the seam calculations

A seam is a change in an expression, ordering or clamp inside the accepted domain.
A domain endpoint is recorded as B and has no valid opposite side. Smooth relations in
the table have no internal table, clamp or regime switch. The library has no scalar
lookup tables. Discrete weighting selection is a fixed caller choice, not an uncertain
coordinate. Integer band selection is outside this scalar pilot.

Step means right limit minus left limit. Slopes are derivatives with respect to the
coordinate named in each row; other inputs stay fixed. The output standard deviation used
for illustration is **0.01 dB** for W, N, R and D, and **1 Hz** for F. The classification
rule is corner when the absolute step is at most 1% of that output standard deviation,
and jump otherwise. A smooth join is therefore labelled corner (smooth) by this rule;
it does not imply unequal derivatives. Numerical residuals below 1e-45 in the W/N/R
identities are reported as zero; F uses the same algebraic identity for its limits.

| Seam and slope coordinate | Join coordinate | Step | Left slope | Right slope | Result |
| --- | --- | --- | --- | --- | --- |
{chr(10).join(numeric_rows() + clamp_rows())}

W uses both forms of `L(x)` from `src/weighting.rs`: `k log1p(x*x)` and
`20 log10(x) + k log1p(1/(x*x))`, with `k=10/ln(10)`. A and C, and the corresponding
`frequency_weighting` branches, inherit all the listed pole joins. Both formulas are
identical as real functions, so steps vanish and slopes match at every pole.

N uses the same identity at `a=1`, where `a=pi*frequency*surface_mass/impedance`.
R swaps the two log energies at `distance=sqrt(Q*R/(16*pi))`; it remains smooth for
all positive Q and R. F switches to the logarithmic formula whenever the direct
floating-point result is nonfinite or nonpositive. Both expressions describe
`sqrt(speed^3*T/(4*ln(10)*V))`, so the real step is zero on every such switching surface.
The F rows illustrate the first product overflow surface at T=V=1 for each precision;
underflow and other intermediate overflow surfaces inherit the same value and derivatives.
Floating-point rounding can move the actual switching surface by a few ulps. These are
model derivatives, not a derivative of the discrete IEEE rounding function.

D is different: `q=(a*sin(theta))^2`, `y=a*cos(theta)`. Below `MIN_POSITIVE` the code
returns zero. Above it the real loss is
`k*(log1p(q*cot(theta)^2) - log(log1p(u)/u))`, `u=q/(1+q*cot(theta)^2)`.
At theta=1.2, its step is `k*q*(cot(theta)^2+1/2)+O(q^2)`; its right slope is
`k*(cot(theta)^2+1/2)+O(q)`. The omitted term is below the 50-digit relative precision
for both thresholds. Left slope is zero. These tiny steps are corners for the stated
0.01 dB output standard deviation. This verdict is **local to theta=1.2**, not uniform
as theta tends to zero. The additional a=1 rows fix a and vary theta; their step
is about 3.01 dB and their right slope is -k/4 with respect to q. They use
`-k*log(log(2/(2-q))/q)=k*log(2)-k*q/4+O(q^2)`.
For fixed finite a and theta tending to zero, the unclamped
limit is `10*log10(1+a^2)`, so a small-angle crossing can instead be a jump: test the
actual angle and the caller's output standard deviation. This is a guard against
assuming every low-q clamp is harmless.

B: the inverse-room expressions use
`q=55.262042231857095*volume/(speed*time)-4*attenuation*volume`.
At q=0, `sabine_absorption_area` has right slope 1 with respect to q, and
`eyring_mean_coefficient` has right slope `1/surface_area`; their value is zero.
For q<0 both return an error, so step and left slope are undefined and the corner/jump
rule does not apply. Eyring time at coefficient=1 is zero; as coefficient increases to
one, its slope tends to negative infinity. Above one is invalid. Ratio/dose zero,
zero positive-only inputs, coefficient bounds, nonfinite outputs and finite-range
failures are also domain boundaries, not seams between two valid formulas.

For smooth functions, use derivatives only on the accepted interior. Examples of
one-sided endpoints are vapour fraction 0 and 1, Poisson ratio 0, and modal frequency 0.
A typical standard deviation is an illustration, never a property guaranteed by this API.

{pages.FOOTER}
"""
    (ROOT / "docs/uncertainty-scope.md").write_text(doc)


if __name__ == "__main__":
    with mp.workdps(50):
        main()
