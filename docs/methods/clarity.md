# Methods of the functions of `clarity`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## clarity

Early-to-late energy ratio of an impulse response in dB (C50 with early_time 0.05 s, C80 with 0.08 s).

Equation: C = 10 log10(Ee / El), Ee and El the energy (sum of squares, relative to the largest sample) of the early and late samples; dB.

Steps: check the inputs; scale by the largest |h|; Kahan sums in sample order; sample i is early when i + 1/2 < early_time sample_rate, else late; Ee/El.

Range and errors: impulse not empty and finite; sample_rate and early_time finite and > 0; NoValue for an impulse of zeros, Ee = 0 or El = 0.

Source: the formula is published in Hak, Wenmaekers and van Luxemburg 2012, Table I, p. 909, and in Goswami eq. 9 to 11 (its sum counts one more early sample than our code; ours fits the integral).

## definition

Early share of the energy of an impulse response (D50 with early_time 0.05 s), a fraction from 0 to 1.

Equation: D = Ee / (Ee + El), no unit.

Steps: as `clarity`: scaled squares, Kahan sums, early when i + 1/2 < early_time sample_rate; D = Ee / (Ee + El).

Range and errors: as `clarity`; NoValue for an impulse of zeros.

Source: the formula is published in Hak, Wenmaekers and van Luxemburg 2012, Table I, p. 909, and in Goswami eq. 9 to 11 (same one-sample difference as `clarity`; the code is kept).

## centre_time

Centre time of an impulse response: the energy-weighted mean time, in seconds.

Equation: Ts = sum(t_i h_i^2) / sum(h_i^2), t_i = i / sample_rate in s.

Steps: scale by the largest |h|; Kahan sums s0 = sum g_i and s1 = sum i g_i with an index counter that adds 1 per sample; Ts = s1 / (s0 sample_rate).

Range and errors: impulse not empty and finite; sample_rate finite and > 0; NoValue for zeros.

Source: the formula is published in Hak, Wenmaekers and van Luxemburg 2012, Table I, p. 909, and in Masovic eq. 6.22.
