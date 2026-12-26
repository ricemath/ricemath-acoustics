# Methods of the functions of `levels`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## equivalent_level

Equivalent continuous level (Leq) of sampled pressures, dB.

Equation: Leq = 10 log10( (1/n) sum p_i^2 / p_ref^2 ).

Steps: m = largest |p|; s = plain sum of (p_i / m)^2 in slice order; Leq = 20 log10(m / p_ref) + 10 log10(s / n). The scaling keeps every square finite.

Range and errors: pressures not empty and finite; reference finite and > 0; NoValue for all zeros.

Source: the definition of Leq, stated here.

## exposure_level

Sound exposure level (SEL) of sampled pressures, dB, for a reference time T0 = 1 s.

Equation: SEL = 10 log10( (sum p_i^2 / sample_rate) / (p_ref^2 T0) ).

Steps: as `equivalent_level` with the scaled sum divided by sample_rate in place of n.

Range and errors: as `equivalent_level`; sample_rate finite and > 0.

Source: the definition of SEL, stated here.

## exposure_level_from_leq

SEL from an Leq and a duration in seconds.

Equation: SEL = Leq + 10 log10(duration / T0), T0 = 1 s.

Derivation: Leq is the level of the mean square, so the energy over the duration is the mean square times the duration; the level of that energy over p_ref^2 T0 is Leq + 10 log10(duration / T0).

Steps: leq + 10 log10(duration).

Range and errors: leq finite; duration finite and > 0.

Source: derived here from the two definitions.

## peak_level

Peak level (Lpeak) of sampled pressures, dB.

Equation: Lpeak = 20 log10( max|p| / p_ref ).

Steps: largest |p|; the formula.

Range and errors: pressures not empty and finite; reference finite and > 0; NoValue for all zeros.

Source: the definition of the peak level, stated here.

## exceedance_level

Level reached or passed by percent of the levels (Ln).

Steps: sort the levels largest first (sort_unstable_by with total_cmp; the slice is reordered); r = the smallest integer r >= 1 with 100 r >= percent n; return the level at rank r.

Range and errors: levels not empty and finite; percent finite, 0 to 100 (InvalidInput `percent`).

Source: none read.

## exponential_mean_squares

Exponentially time-weighted mean square of a pressure signal.

Equation: y_n = y_(n-1) + g (p_n^2 - y_(n-1)), y_-1 = 0, g = 1 - exp(-1 / (sample_rate time_constant)).

Steps: one pass over the samples, writing y_n to out.

Range and errors: pressures not empty and finite; sample_rate and time_constant finite and > 0; out at least as long as pressures.

Source: none read.

## max_time_weighted_level

Largest time-weighted level (Lmax), dB.

Equation: 10 log10( max y_n / p_ref^2 ), y_n as in `exponential_mean_squares`.

Steps: the samples are scaled before squaring; the recursion; the maximum; the level.

Range and errors: as `exponential_mean_squares`; reference finite and > 0.

Source: none read.

## daily_exposure_level

Exposure level of a day from levels and durations.

Equation: 10 log10( sum(t_i 10^(L_i / 10)) / reference_duration ).

Steps: sum of the duration times the power ratio, divided by the reference duration, then the level.

Range and errors: slices not empty and of the same length (InvalidInput `durations`); NoValue for zero exposure or a result that is not finite.

Source: none read.

## noise_dose

Noise dose in percent.

Equation: 100 sum(t_i / T_i) over the parts with L_i >= threshold; T_i = criterion_duration 2^(-(L_i - criterion_level) / exchange_rate).

Steps: as the equation.

Range and errors: slices not empty, same length; NoValue when no part is selected, the dose is zero or the result is not finite.

Source: none read.

## allowed_duration

Allowed duration at a level.

Equation: criterion_duration 2^(-(level - criterion_level) / exchange_rate).

Steps: the equation.

Range and errors: level finite; criterion_duration and exchange_rate finite and > 0; NoValue for zero or not finite.

Source: none read.

## dose_to_twa

Time-weighted average level from a dose in percent.

Equation: criterion_level + exchange_rate log2(dose / 100), dB.

Steps: the equation.

Range and errors: inputs finite, dose > 0; NoValue for zero dose or not finite.

Source: none read.
