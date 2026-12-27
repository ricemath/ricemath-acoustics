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

Definition: let the N levels be sorted from the largest to the smallest, l_(1) >= l_(2) >= ... >= l_(N). The level at rank r is reached or passed by r of the N samples, a share r / N. Ln, the level reached or passed for n percent of the samples, is the level at the smallest rank r >= 1 with r / N >= n / 100, in the code 100 r >= n N (the nearest-rank rule). Edge cases: n = 0 gives r = 1, the largest level; n = 100 gives r = N, the smallest; a share between two ranks is rounded up to the next rank (no interpolation); equal levels are the same value at either rank, so ties need no rule; the order of the slice is not kept (it is sorted in place). NaN and infinite levels are errors, percent outside 0 to 100 is an error.

## exponential_mean_squares

Exponentially time-weighted mean square of a pressure signal.

Equation: y_n = y_(n-1) + g (p_n^2 - y_(n-1)), y_-1 = 0, g = 1 - exp(-1 / (sample_rate time_constant)).

Steps: one pass over the samples, writing y_n to out.

Range and errors: pressures not empty and finite; sample_rate and time_constant finite and > 0; out at least as long as pressures.

Derivation: a first-order low-pass of the square of the pressure is y' = (p^2 - y) / tau. In one sample step of length 1 / fs the code holds p^2 = P constant. Then (y - P)' = -(y - P) / tau, so y(t) = P + (y0 - P) exp(-t / tau). With t = 1 / fs and y0 = y_(n-1): y_n = P + (y_(n-1) - P) e = y_(n-1) + (1 - e)(P - y_(n-1)) where e = exp(-1 / (fs tau)); that is g = 1 - e = -expm1(-1 / (sample_rate time_constant)) and P = p_n^2, the equation above. The start y_-1 = 0 is the choice of the code (a meter at rest). The step is exact for a pressure that is held in each step; it is the recursion of the code, not an approximation of its own.

## max_time_weighted_level

Largest time-weighted level (Lmax), dB.

Equation: 10 log10( max y_n / p_ref^2 ), y_n as in `exponential_mean_squares`.

Steps: the samples are scaled before squaring; the recursion; the maximum; the level.

Range and errors: as `exponential_mean_squares`; reference finite and > 0.

Derivation: the level of the time-weighted mean square y is 10 log10(y / p_ref^2) (the definition of a level, see equivalent_level). The logarithm rises with y, so the largest level belongs to the largest y_n of the recursion of exponential_mean_squares, and Lmax = 10 log10(max y_n / p_ref^2). The code divides the samples by the largest |p| before it squares them: the recursion is linear in p^2, so y scales with the square of that factor, and the level is corrected by 20 log10 of it; this gives the same value without overflow.

## daily_exposure_level

Exposure level of a day from levels and durations.

Equation: 10 log10( sum(t_i 10^(L_i / 10)) / reference_duration ).

Steps: sum of the duration times the power ratio, divided by the reference duration, then the level.

Range and errors: slices not empty and of the same length (InvalidInput `durations`); NoValue for zero exposure or a result that is not finite.

Derivation: a part i has the level L_i, so its mean square pressure is p_i^2 = p_ref^2 10^(L_i / 10) for the duration t_i. The sound energy is proportional to the integral of p^2 dt, which is p_ref^2 sum t_i 10^(L_i / 10). The exposure level of the day is the level of that integral over p_ref^2 T0, with T0 the reference_duration: L = 10 log10( sum t_i 10^(L_i / 10) / T0 ). The code does the sum in the log domain (log_sum) and subtracts log10 of T0, the same value. Edge cases: no exposure (sum 0) or a result that is not finite gives NoValue.

## noise_dose

Noise dose in percent.

Equation: 100 sum(t_i / T_i) over the parts with L_i >= threshold; T_i = criterion_duration 2^(-(L_i - criterion_level) / exchange_rate).

Steps: as the equation.

Range and errors: slices not empty, same length; NoValue when no part is selected, the dose is zero or the result is not finite.

Derivation: the rule of a user (an exposure rule is a definition, not a result): a level L_c is allowed for the time T_c, and a rise of the level by the exchange rate q halves the allowed time, so T(L) = T_c 2^(-(L - L_c) / q) (see allowed_duration). A part with level L_i and duration t_i uses the share t_i / T_i of the allowed time. The dose in percent is the sum of the shares times 100: D = 100 sum t_i / T_i. The parts with L_i below the threshold are not counted (the test L_i >= threshold). Edge cases: no part selected, a dose of 0 or a result that is not finite gives NoValue.

## allowed_duration

Allowed duration at a level.

Equation: criterion_duration 2^(-(level - criterion_level) / exchange_rate).

Steps: the equation.

Range and errors: level finite; criterion_duration and exchange_rate finite and > 0; NoValue for zero or not finite.

Definition: the user rule of the exchange rate q: at the criterion level L_c the allowed duration is T_c, and every rise of the level by q halves it, every fall by q doubles it. T(L) = T_c 2^(-(L - L_c) / q). Check: L = L_c gives T_c; L = L_c + q gives T_c / 2. Edge cases: level and criterion_level finite; criterion_duration and exchange_rate > 0; a result of 0 (underflow) or not finite gives NoValue.

## dose_to_twa

Time-weighted average level from a dose in percent.

Equation: criterion_level + exchange_rate log2(dose / 100), dB.

Steps: the equation.

Range and errors: inputs finite, dose > 0; NoValue for zero dose or not finite.

Derivation: the time-weighted average level is the constant level L that, held for the criterion time T_c, gives the same dose D. A constant level for T_c gives the dose 100 T_c / T(L) = 100 2^((L - L_c) / q) with T(L) of allowed_duration. Set it equal to D: 2^((L - L_c) / q) = D / 100, so L = L_c + q log2(D / 100). The code writes log2(D / 100) as (log10 D - 2) / log10 2. Edge cases: dose 0 gives NoValue (the level is minus infinity), a negative dose is an error.
