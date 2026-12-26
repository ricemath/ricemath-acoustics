# Methods of the functions of `room`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

K = 24 ln 10 = 55.262042231857095 (the 60 dB decay of a diffuse field; K / c = 0.161 s/m at 343 m/s). m is the power attenuation coefficient of the air in 1/m (0 for none). Any consistent set of units works.

## absorption_area

Equivalent absorption area of a room.

Equation: A = sum S_i alpha_i (S_i in m^2, alpha_i without unit).

Steps: check areas (slice not empty, finite, each >= 0), coefficients (same length, each finite in [0, 1]); plain sum in slice order; NoValue when the sum is not finite.

Range and errors: InvalidInput "areas" or "coefficients".

Source: the definition of the equivalent absorption area is this section.

## mean_absorption_coefficient

Area-weighted mean of the absorption coefficients.

Equation: alpha_mean = (sum S_i alpha_i) / (sum S_i).

Steps: same checks as absorption_area; two plain sums in slice order; divide.

Range and errors: as absorption_area; NoValue when the total area is 0.

Source: the definition of the area-weighted mean is this section.

## sabine_reverberation_time

Reverberation time of a diffuse room from its volume and absorption area.

Equation: T = K V / (c (A + 4 m V)), V in m^3, A in m^2, c in m/s, T in s.

Steps: check volume and speed > 0, absorption_area and attenuation >= 0, all finite; denominator c (A + (4 m) V); when it is <= 0 return NoValue (no absorption, infinite time); T = (K V) / denominator.

Range and errors: InvalidInput with the name of the argument; NoValue for no absorption or a result not finite.

Source: no source read for the Sabine formula (spec/room.yaml: read none, locator missing).

## eyring_reverberation_time

Reverberation time with the logarithmic (Eyring) absorption term.

Equation: T = K V / (c (-S ln(1 - alpha) + 4 m V)).

Steps: check volume, surface_area, speed > 0, mean_coefficient finite in [0, 1], attenuation >= 0; the area is -S ln_1p(-alpha) (ln_1p keeps the digits of a small alpha); then as sabine_reverberation_time. A coefficient of 1 gives a time of 0.

Range and errors: as sabine_reverberation_time.

Source: no source read for the Eyring formula (spec/room.yaml: read none, locator missing).

## sabine_absorption_area

Absorption area that a target Sabine reverberation time needs.

Equation: from T = K V / (c (A + 4 m V)): A = K V / (c T) - 4 m V.

Derivation: multiply both sides of the Sabine equation by c (A + 4 m V) / T, which is positive, to get A + 4 m V = K V / (c T); subtract 4 m V. The starting equation is the one of sabine_reverberation_time (its source is in the gap list).

Steps: check volume, reverberation_time, speed > 0, attenuation >= 0; q = (K V) / (c T) - (4 m) V; when q < 0 return NoValue (the air alone gives a shorter time than the target); else q.

Range and errors: InvalidInput with the name; NoValue when q < 0 or not finite.

## eyring_mean_coefficient

Mean absorption coefficient that a target Eyring time needs.

Equation: from T = K V / (c (-S ln(1 - alpha) + 4 m V)): alpha = 1 - exp(-q / S), q = K V / (c T) - 4 m V.

Derivation: solving the Eyring equation for the area gives -S ln(1 - alpha) = q; divide by S, take the exponential of the negative, subtract from 1. The starting equation is the one of eyring_reverberation_time (its source is in the gap list).

Steps: checks as sabine_absorption_area plus surface_area > 0; q as there, NoValue when q < 0; alpha = -expm1(-q / S) (expm1 keeps the digits of a small q / S).

Range and errors: as sabine_absorption_area.

## millington_reverberation_time

Reverberation time with the logarithmic term of each surface alone.

Equation: T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V)).

Steps: check volume, areas and coefficients as absorption_area, speed, attenuation; the area is the plain sum in slice order of -S_i ln_1p(-alpha_i); then as sabine_reverberation_time.

Range and errors: as sabine_reverberation_time; a surface with S > 0 and alpha = 1 gives a time of 0; with S = 0 and alpha = 1 the term is not finite (NoValue).

Source: no source read for the Millington formula (spec/room.yaml: read none, locator missing).

## room_constant

Room constant R of a room, in m^2.

Equation: R = A / (1 - alpha_mean), with A = S alpha_mean.

Steps: check absorption_area > 0, mean_coefficient finite in [0, 1] and less than 1; divide.

Range and errors: InvalidInput "absorption_area" or "mean_coefficient"; NoValue when not finite.

Source: the usual definition of the room constant R = S alpha / (1 - alpha), written with A = S alpha; stated here.

## critical_distance

Distance from a source at which the direct and the reverberant sound energy are equal.

Equation: r_c = sqrt(Q R / (16 pi)), Q the directivity factor, R the room constant (m^2); r_c in m.

Steps: check directivity > 0 and room_constant > 0; (sqrt(Q) / (4 sqrt(pi))) sqrt(R).

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read for the model of a direct field Q / (4 pi r^2) and a diffuse field 4 / R; the equation comes from setting them equal.

## direct_reverberant_level

Sound pressure level in a room at a distance from a source, from the direct and the reverberant field.

Equation: L = L_W + 10 log10 (Q / (4 pi r^2) + 4 / R) (r in m, R in m^2, L_W the power level in dB).

Steps: both terms in the log domain: direct = ln Q - ln 4 - ln pi - 2 ln r; diffuse = ln 4 - ln R; energy_log = max + ln_1p(exp(min - max)); L = L_W + (10 / ln 10) energy_log. No overflow for an extreme input.

Range and errors: power_level, directivity, distance and room_constant > 0 (check_positive for each; the code also rejects a power_level of 0 dB or less, a limit of the code that the physics does not need); NoValue when not finite.

Source: no source read for the sum of the two fields; this is the model of critical_distance.

## schroeder_frequency

Frequency above which the modes of a room overlap.

Equation: f_S = c^(3/2) sqrt(T) / (2 sqrt(ln 10) sqrt(V)) (about 2093 sqrt(T / V) for c = 343 m/s; T in s, V in m^3, f_S in Hz).

Steps: check T, V, c > 0; the product form in the caller's type; when it is not finite or not positive, the same value in the log domain exp(((3 ln c + ln T - ln V - ln(4 ln 10)) / 2)).

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read. The paper schroeder1965 in works.toml is on the decay curve and does not give this frequency.

## rectangular_mode_frequency

Natural frequency of a mode of a rectangular room with rigid walls.

Equation: f = (c / 2) sqrt((nx / Lx)^2 + (ny / Ly)^2 + (nz / Lz)^2), Lx, Ly, Lz in m, orders nx, ny, nz whole numbers >= 0, not all 0.

Derivation: start from the wave equation p_tt = c^2 (p_xx + p_yy + p_zz) with zero normal gradient of p at the walls x = 0, Lx and the same for y and z. The product p = cos(nx pi x / Lx) cos(ny pi y / Ly) cos(nz pi z / Lz) cos(2 pi f t) has zero normal gradient at all walls, and the wave equation gives (2 pi f)^2 = c^2 pi^2 ((nx / Lx)^2 + (ny / Ly)^2 + (nz / Lz)^2); solve for f. These are all the modes because the cosines are a complete set on the box.

Steps: check lengths and speed > 0; all orders 0 gives NoValue; each component (c / L) (n / 2); the largest is taken as scale and the result is scale sqrt(sum (b / scale)^2) so a square cannot overflow; a component that under- or overflows is calculated in the log domain.

Range and errors: InvalidInput "lengths" or "speed"; NoValue for the zero order or a result not finite.

## mode_count

Number of modes below a frequency in a room (the asymptotic count).

Equation: N(f) = (4 pi / 3) V (f/c)^3 + (pi / 4) S (f/c)^2 + (L / 8) (f/c); V in m^3, S the total surface in m^2, L the sum of the edge lengths in m.

Steps: check volume, area, edge_length, speed > 0 and frequency >= 0; q = f / c; q ((4/3 pi V q + pi S / 4) q + L / 8).

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read for the count (volume, surface and edge terms).

## modal_density

Number of modes for each hertz at a frequency (derivative of the count).

Equation: dN/df = 4 pi V f^2 / c^3 + (pi / 2) S f / c^2 + L / (8 c).

Derivation: differentiate each term of the equation of mode_count with respect to f: d/df (4 pi V f^3 / (3 c^3)) = 4 pi V f^2 / c^3, d/df (pi S f^2 / (4 c^2)) = pi S f / (2 c^2), d/df (L f / (8 c)) = L / (8 c). The starting equation is that of mode_count (its source is in the gap list).

Steps: same checks as mode_count; q = f / c; ((4 pi V q + pi S / 2) q + L / 8) / c.

Range and errors: as mode_count.

## mean_free_path

Mean free path of a sound ray in a diffuse room.

Equation: l = 4 V / S (m).

Steps: check volume and area > 0; (V / S) 4.

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read for the 4 V / S rule.

## fitzroy_reverberation_time

Reverberation time of a room with three pairs of opposite surfaces (Fitzroy).

Equation: T = (24 ln 10 / c) (V / S_tot) sum_i (S_i / S_tot) / (-ln(1 - alpha_i)), S_tot the sum of the three areas.

Steps: check volume, speed > 0, each of the three areas > 0 and each coefficient finite in (0, 1]; sum of the areas; a term with alpha = 1 is left out of the sum; T = (24 ln 10 / c) (V / S_tot) sum.

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read. The code does not use air attenuation. When all coefficients are 1 the sum is 0 and the time is 0.
