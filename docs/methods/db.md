# Methods of the functions of `db`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## db_from_power_ratio

Level in dB of a power ratio.

Equation: L = 10 log10(r), r the power ratio, L in dB.

Steps: check r finite and > 0; 10 log10(r).

Range and errors: r > 0, else InvalidInput; a result that is not finite gives NoValue.

Source: the definition of the decibel, stated here.

## db_from_amplitude_ratio

Level in dB of an amplitude (field quantity) ratio.

Equation: L = 20 log10(r), L in dB.

Steps: check r finite and > 0; 20 log10(r).

Range and errors: r > 0, else InvalidInput; NoValue when not finite.

Source: the definition of the decibel for field quantities (power goes with the square of the amplitude), stated here.

## power_ratio_from_db

Power ratio of a level in dB.

Equation: r = 10^(L / 10).

Steps: check L finite; exp10(L / 10).

Range and errors: L finite; NoValue when the result overflows or is not finite.

Source: the inverse of the definition L = 10 log10(r).

## amplitude_ratio_from_db

Amplitude ratio of a level in dB.

Equation: r = 10^(L / 20).

Steps: check L finite; exp10(L / 20).

Range and errors: L finite; NoValue when the result overflows or is not finite.

Source: the inverse of the definition L = 20 log10(r).

## db_sum

Level of the energy sum of levels (incoherent sources).

Equation: L = 10 log10( sum 10^(L_i / 10) ), dB.

Derivation: start from L_i = 10 log10(P_i / P0) (definition) and from the addition of the powers of incoherent sources, P = sum P_i. Then P_i / P0 = 10^(L_i / 10), so L = 10 log10(sum 10^(L_i / 10)). With m = max L_i the factor 10^(m / 10) comes out of the sum: L = m + 10 log10( sum 10^((L_i - m) / 10) ), and no term overflows.

Steps: m = largest level; s = sum of exp10((L_i - m) / 10) in slice order; m + 10 log10(s).

Range and errors: not empty, each level finite; NoValue when the result is not finite.

Source: derived here from the two starting equations above.

## db_mean

Level of the energy mean of levels.

Equation: L = 10 log10( (1/n) sum 10^(L_i / 10) ), dB.

Derivation: from the definition L_i = 10 log10(P_i / P0) the mean power ratio is (1/n) sum 10^(L_i / 10). With m = max L_i and e_i = 10^((L_i - m) / 10) - 1 = expm1((L_i - m) ln(10) / 10), the mean is 10^(m / 10) (1 + (sum e_i) / n), so L = m + (10 / ln 10) ln1p((sum e_i) / n). The form keeps its accuracy near 0 dB.

Steps: m; e_i by expm1; sum in slice order; n counted by adding 1; the formula above.

Range and errors: not empty, each level finite; NoValue when not finite.

Source: derived here from the definition of the decibel.

## db_difference

Level of the energy difference total minus background.

Equation: L = 10 log10( 10^(T / 10) - 10^(B / 10) ), dB.

Derivation: from the definition of the level, the powers are P0 10^(T / 10) and P0 10^(B / 10); the power of the source alone is their difference. With d = T - B: L = T + 10 log10(1 - 10^(-d / 10)) = T + 10 log10(r), r = -expm1(-d ln(10) / 10). The form keeps its accuracy when T is just above B.

Steps: d = total - background; r; total + 10 log10(r).

Range and errors: total and background finite; d > 0, else InvalidInput or NoValue as in the code; NoValue when not finite.

Source: derived here from the definition of the decibel.
