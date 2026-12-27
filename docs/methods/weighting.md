# Methods of the functions of `weighting`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## a_weighting

A frequency weighting in dB at a frequency in Hz.

Equation: A(f) = 2.000 - 2 L(f1/f) - L(f2/f) - L(f3/f) - 2 L(f/f4), with L(x) = 10 log10(1 + x^2). Poles (Hz): f1 = 20.598997057568145, f2 = 107.65264864304628, f3 = 737.8622307362899, f4 = 12194.21714799801. The constant 2.000 dB is the stated normalisation, so the value at 1000 Hz is 0.000344 dB, not 0.

Steps: check frequency finite and > 0 (InvalidInput "frequency"); evaluate in f64: L(x) = k ln_1p(x x) for x <= 1, else 20 log10(x) + k ln_1p(y y) with y = 1/x, k = 10/ln 10; subtract in the order ((((2 - 2 L(f1/f)) - L(f2/f)) - L(f3/f)) - 2 L(f/f4)); round once to the type. This form does not overflow for a large frequency.

Range and errors: InvalidInput for a frequency not finite or <= 0; NoValue when the result is not finite in the type.

Source: the design values and the poles were read for the project on 2026-12-26 by a separate reader in Hedegaard 1997 (page 16), Owusu-Ansah 1976 and NBS TN 931 (pages 102 and 105); the run did not read them, and IEC 61672-1 was not read. The curve was chosen by a committee; this repository derives only the pole values from the design values.

## c_weighting

C frequency weighting in dB at a frequency in Hz.

Equation: C(f) = 0.062 - 2 L(f1/f) - 2 L(f/f4), same L and poles as a_weighting; value at 1000 Hz is the rounded normalisation 0.062 dB less the pole terms.

Steps: as a_weighting, with the sum (0.062 - 2 L(f1/f)) - 2 L(f/f4).

Range and errors: as a_weighting.

Source: as a_weighting.

## frequency_weighting

The weighting chosen by a value of the enum Weighting: A, C or Z.

Equation: A and C as above; Z(f) = 0 dB for every valid f.

Steps: a match; A calls a_weighting, C calls c_weighting, Z checks frequency finite and > 0 and returns 0.

Range and errors: as a_weighting.

Source: the definition of the Z weighting (flat) is this section; A and C see above.

## weighting_filter

Second-order sections of a digital filter that follows the A or C weighting at a sample rate.

Steps: check finite sample_rate > 0, and > 2000 Hz for A and C (Z gives 0 sections); the sos slice holds at least 3 sections for A (2 for C). Map each analogue pole F_i to p_i = exp(-2 pi F_i / fs). The first section has denominator [1, -2 p1, p1^2]. For A, section 2 has denominator [1, -(p2+p3), p2 p3]. Both low sections have numerator [1, -2, 1]; C has only the first low section. The last section has denominator [1, -2 p4, p4^2]. Fit its numerator at 0 Hz, 0.32 m and 0.45 m, where m = min(fs, 48000). Match the gain to the analogue weighting at 1000 Hz by scaling the first numerator. Design and normalize in f64 through libm, then round each coefficient once to T.

Derivation of the last numerator: put s = sin^2(pi f / fs). For coefficients [b0,b1,b2], squared magnitude is (b0+b1+b2)^2 (1-s) + (b0-b1+b2)^2 s - 16 b0 b2 s (1-s). Divide the squared analogue magnitude by the squared response of the low sections and multiply by the squared magnitude of the last denominator. Fit this target as a quadratic in s at the three frequencies; at DC use the finite limit after cancelling the low-section zeros. Recover a real numerator from the quadratic. The final gain match supplies the rounded analogue normalization constants.

Range and errors: InvalidInput for sample_rate not finite and positive, A/C sample_rate not > 2000, or a short sos slice; NoValue when the gain is not finite.

Source: this digital design is derived in this repository (matched poles, fitted last numerator, gain match at 1000 Hz); no external algorithm source was used.

From 10 Hz to the smaller of 20 kHz and 0.45 fs, the sampled maximum absolute
error against the A or C curve is shown below, rounded to 0.001 dB. These are
`f64` measurements from `tests/weighting_documentation.rs::measured_curve_error_table`
using 20001 logarithmically spaced frequencies per rate and curve.

| Sample rate (Hz) | A error (dB) | C error (dB) |
| --- | --- | --- |
| 8000 | 0.069 | 0.081 |
| 16000 | 0.130 | 0.131 |
| 22050 | 0.156 | 0.156 |
| 32000 | 0.181 | 0.181 |
| 44100 | 0.196 | 0.196 |
| 48000 | 0.199 | 0.199 |
| 96000 | <0.001 | <0.001 |
| 192000 | <0.001 | <0.001 |

Tests bound the error by 0.21 dB at the listed rates through 48000 Hz and by
0.001 dB at 96000 and 192000 Hz. Between 0.45 fs and Nyquist, a separate sweep
of 1000 frequencies below Nyquist stays within 0.75 dB at the listed rates
of 32000 Hz and less. The filter is not claimed to meet a class of IEC 61672-1.

## sos_response_db

Magnitude response in dB of a cascade of second-order sections at a frequency.

Equation: H(z) = (b0 + b1 z^-1 + b2 z^-2) / (1 + a1 z^-1 + a2 z^-2) per section; level = sum over sections of 10 log10(|N|^2) - 10 log10(|D|^2).

Derivation: on the unit circle z = e^{j w}, w = 2 pi f / fs. N = b0 + b1 e^{-jw} + b2 e^{-2jw} = e^{-jw} (b0 e^{jw} + b1 + b2 e^{-jw}), and |e^{-jw}| = 1, so |N|^2 = ((b0 + b2) cos w + b1)^2 + ((b0 - b2) sin w)^2. The denominator has b0 = 1, b1 = a1, b2 = a2 in the same form. The decibel level of a power ratio is 10 log10; the sections multiply, so the levels add.

Steps: check each coefficient finite and a0 = 1; frequency and sample_rate finite and > 0; frequency < fs / 2; compute w, c = cos w, s = sin w; for each section add 10 (log10 |N|^2 - log10 |D|^2).

Range and errors: InvalidInput for a nonfinite coefficient, a0 != 1, or a frequency not below Nyquist; NoValue for a result not finite.

## sos_filter

Filters samples through a cascade of second-order sections, keeping the state between calls.

Equation (per section): y[n] = b0 x[n] + b1 x[n-1] + b2 x[n-2] - a1 y[n-1] - a2 y[n-2].

Derivation: the code uses two state values s0, s1 (transposed direct form II): y[n] = b0 x[n] + s0[n-1]; s0[n] = b1 x[n] - a1 y[n] + s1[n-1]; s1[n] = b2 x[n] - a2 y[n]. Substituting s0[n-1] = b1 x[n-1] - a1 y[n-1] + s1[n-2] and s1[n-2] = b2 x[n-2] - a2 y[n-2] into the first line gives the difference equation above, so the state form and the equation agree.

Steps: check every coefficient finite and a0 = 1; state has one entry for each section, finite; input finite; out at least as long as input. For each sample the output of a section is the input of the next; every update is checked finite (NoValue).

Range and errors: InvalidInput "sos", "state", "input", "out"; NoValue on overflow.

## weighted_band_levels

Band levels plus the weighting at the exact centre frequency of each band.

Equation: L_w,i = L_i + W(f_i), f_i = exact centre of band first_index + i.

Steps: check fraction >= 1, band_levels not empty and finite, out long enough; for each i the index is first_index + i (checked for overflow); the centre comes from bands::exact_centre_frequency; out[i] = level + frequency_weighting.

Range and errors: InvalidInput for fraction 0, bad slices; NoValue for an index overflow or a result not finite.

Source: the definition of a weighted band level is this section.

## weighted_total_level

Total level in dB of weighted band levels.

Equation: L = 10 log10 sum_i 10^(L_w,i / 10), L_w,i = L_i + W(f_i).

Steps: as weighted_band_levels for each band; the largest weighted level m is found first; sum 10^((L_w,i - m)/10), then L = m + 10 log10(sum). The shift by m is the same sum and does not overflow.

Range and errors: as weighted_band_levels; NoValue when the result is not finite.

Source: the definition of the level sum is this section.
