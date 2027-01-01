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

Derivation: take a diffuse field with the energy density E, the same at every point. A wall of the area element dS takes the intensity E c / 4: the intensity from the direction theta is E c cos(theta) dOmega / (4 pi), and the integral over the half space is (E c / (4 pi)) 2 pi integral_0^(pi/2) cos(theta) sin(theta) dtheta = E c / 4. The walls with the absorption area A therefore take the power (c / 4) A E, and the air takes m c V E (m the power attenuation coefficient in 1/m). The energy V E falls as V dE/dt = -(c / 4) A E - m c V E, so E = E0 exp(-c (A + 4 m V) t / (4 V)). The level falls by 60 dB when E falls by 10^6: c (A + 4 m V) T / (4 V) = 6 ln 10, so T = 24 ln(10) V / (c (A + 4 m V)) = K V / (c (A + 4 m V)), with K = 24 ln 10 = 55.26. The check of the code: no absorption (denominator <= 0) is an infinite time, NoValue.

## eyring_reverberation_time

Reverberation time with the logarithmic (Eyring) absorption term.

Equation: T = K V / (c (-S ln(1 - alpha) + 4 m V)).

Steps: check volume, surface_area, speed > 0, mean_coefficient finite in [0, 1], attenuation >= 0; the area is -S ln_1p(-alpha) (ln_1p keeps the digits of a small alpha); then as sabine_reverberation_time. A coefficient of 1 gives a time of 0.

Range and errors: as sabine_reverberation_time.

Derivation: as in sabine_reverberation_time, the diffuse field gives c S / (4 V) wall hits for each second (see mean_free_path), but each hit keeps the share (1 - alpha) of the energy, alpha the mean coefficient. After a time t the factor is (1 - alpha)^(c S t / (4 V)) = exp(c S t ln(1 - alpha) / (4 V)), a decay with the rate -c S ln(1 - alpha) / (4 V) in place of c A / (4 V). The air term is as before. So A of Sabine is replaced by -S ln(1 - alpha), and T = K V / (c (-S ln(1 - alpha) + 4 m V)). For small alpha, -ln(1 - alpha) is near alpha and the two forms agree. alpha = 1 gives the time 0 (the code uses ln_1p to keep digits).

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

Derivation: as in eyring_reverberation_time, but the surfaces are hit in proportion to their area: a hit is on the surface i with the probability S_i / S, S = sum S_i. The mean of the logarithm of the factor per hit is sum (S_i / S) ln(1 - alpha_i). With c S / (4 V) hits for each second the decay rate is -c sum S_i ln(1 - alpha_i) / (4 V), so the term -S ln(1 - alpha) of Eyring becomes sum -S_i ln(1 - alpha_i), and T = K V / (c (sum -S_i ln(1 - alpha_i) + 4 m V)). A surface with alpha_i = 1 and S_i > 0 makes the time 0; with S_i = 0 the term is not finite (NoValue).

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

Derivation: starting equations are the two fields of direct_reverberant_level. The direct intensity of a source with directivity Q is Q W / (4 pi r^2) and the reverberant intensity is 4 W / R. At the critical distance they are equal: Q / (4 pi r^2) = 4 / R, so r^2 = Q R / (16 pi) and r_c = sqrt(Q R / (16 pi)) = (sqrt(Q) / (4 sqrt(pi))) sqrt(R), the form of the code. W cancels; Q and R must be > 0.

## direct_reverberant_level

Sound pressure level in a room at a distance from a source, from the direct and the reverberant field.

Equation: L = L_W + 10 log10 (Q / (4 pi r^2) + 4 / R) (r in m, R in m^2, L_W the power level in dB).

Steps: both terms in the log domain: direct = ln Q - ln 4 - ln pi - 2 ln r; diffuse = ln 4 - ln R; energy_log = max + ln_1p(exp(min - max)); L = L_W + (10 / ln 10) energy_log. No overflow for an extreme input.

Range and errors: power_level, directivity, distance and room_constant > 0 (check_positive for each; the code also rejects a power_level of 0 dB or less, a limit of the code that the physics does not need); NoValue when not finite.

Derivation: the direct field of a source with the power W and the directivity Q is I = Q W / (4 pi r^2) (the power W / (4 pi r^2) of a sphere, times Q). The reverberant field: after the first reflection the power W (1 - alpha) is left, and in the stationary state it equals what the walls take, E c S alpha / 4 (see sabine_reverberation_time). So E c = 4 W (1 - alpha) / (S alpha) = 4 W / R with R = S alpha / (1 - alpha), the room constant. The two parts add as energy: I_sum = W (Q / (4 pi r^2) + 4 / R). The level is L = L_W + 10 log10(Q / (4 pi r^2) + 4 / R). The reference values cancel when the characteristic impedance is 400 rayl: p^2 = rho c I, p_ref^2 = 4e-10 Pa^2 and W_ref = 1e-12 W give p^2 / p_ref^2 = 400 I / 4e-10 = I / 1e-12 for rho c = 400; for another rho c the result is off by 10 log10(rho c / 400) dB. The code sums the two terms in the log domain, the same value.

## schroeder_frequency

Frequency above which the modes of a room overlap.

Equation: f_S = c^(3/2) sqrt(T) / (2 sqrt(ln 10) sqrt(V)) (about 2093 sqrt(T / V) for c = 343 m/s; T in s, V in m^3, f_S in Hz).

Steps: check T, V, c > 0; the product form in the caller's type; when it is not finite or not positive, the same value in the log domain exp(((3 ln c + ln T - ln V - ln(4 ln 10)) / 2)).

Range and errors: InvalidInput with the name; NoValue when not finite.

Derivation: the decay of the energy of one mode is exp(-2 d t) with the damping d, so 60 dB (a factor 10^6) takes T = 3 ln(10) / d. The half-power width of the resonance is d / pi, so the bandwidth of a mode is B = 3 ln(10) / (pi T), about 2.2 / T. The modal density at the frequency f is dN/df = 4 pi V f^2 / c0^3 (the leading term of modal_density). The modes overlap when three modes are in one bandwidth (the definition used here): 4 pi V f^2 B / c0^3 = 3. Put B in it: 4 pi V f^2 3 ln(10) / (pi T c0^3) = 3, so f^2 = c0^3 T / (4 V ln 10) and f = c0^(3/2) sqrt(T) / (2 sqrt(ln 10) sqrt(V)), the form of the code (about 2093 sqrt(T / V) for c0 = 343 m/s). The number three is the choice of the definition.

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

Derivation: a rectangular room a x b x c with rigid walls has the modes k = pi (n1 / a, n2 / b, n3 / c), n_i = 0, 1, 2, ... (see rectangular_mode_frequency), not all 0. A mode is below f when |k| <= 2 pi f / c0, that is (n1 / a)^2 + (n2 / b)^2 + (n3 / c)^2 <= (2 f / c0)^2: a lattice point in the octant of an ellipsoid with the half axes 2 f a / c0, 2 f b / c0, 2 f c / c0. For a sum over n >= 0 of a smooth function g that falls to 0 at the boundary, the first Euler-Maclaurin step is sum g(n) = integral g dn + g(0) / 2. Apply it to each of the three indices. The integral is the volume of the octant: (1/8) (4 pi / 3) (2 f / c0)^3 a b c = (4 pi / 3) V (f / c0)^3. The terms with one index at 0 have the weight 1/2 and are the area of the quarter ellipse on each wall plane: (pi / 4) (2 f / c0)^2 b c / 2 = (pi / 2) (f / c0)^2 b c and the same for the other two; the sum is (pi / 2)(f / c0)^2 (ab + bc + ca) = (pi / 4) S (f / c0)^2 with S = 2 (ab + bc + ca). The terms with two indices at 0 have the weight 1/4 and the length of the axis, (1/4)(2 f / c0) a and the same for b, c; the sum is (f / c0)(a + b + c) / 2 = (L / 8)(f / c0) with L = 4 (a + b + c) the sum of the edge lengths. The corner term (weight 1/8, minus the mode with all n = 0) is a constant and is not written. The count is an asymptotic estimate; the code does not claim that it is the exact lattice count.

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

Derivation: in the diffuse field the wall takes the intensity E c / 4 (see sabine_reverberation_time). Let the sound be N particles in the volume V; each particle has the speed c, and the rate of hits on the surface S is (N / V) c S / 4 (the same factor 1/4 as for the intensity). One particle hits the surface at the rate c S / (4 V). The mean time between two hits is 4 V / (c S), and the path in that time is c times it: l = 4 V / S.

## fitzroy_reverberation_time

Reverberation time of a room with three pairs of opposite surfaces (Fitzroy).

Equation: T = (24 ln 10 / c) (V / S_tot) sum_i (S_i / S_tot) / (-ln(1 - alpha_i)), S_tot the sum of the three areas.

Steps: check volume, speed > 0, each of the three areas > 0 and each coefficient finite in (0, 1]; sum of the areas; a term with alpha = 1 is left out of the sum; T = (24 ln 10 / c) (V / S_tot) sum.

Range and errors: InvalidInput with the name; NoValue when not finite.

Source: no source read. The code does not use air attenuation. When all coefficients are 1 the sum is 0 and the time is 0.

## fitzroy_reverberation_time_u

The value is obtained by calling `fitzroy_reverberation_time` in the caller's float type,
with no change to its operations or its source gap. This section derives the uncertainty
of that given relation, not the room model itself. Its inputs are volume in m³, three
paired-wall areas in m², three dimensionless absorption coefficients, and speed in m/s.

Write each independent input as x_i + e_i with E[e_i] = 0 and E[e_i²] = u_i².
The first-order Taylor expansion gives f(x+e) - f(x) = sum_i g_i e_i.
Squaring and taking expectations eliminates cross terms because independent zero-mean
errors have E[e_i e_j] = 0. Thus u_f² = sum_i (g_i u_i)², in seconds squared.
The algorithm accumulates these contributions with hypot, without storing covariance.

The gradient is estimated in f64: central differences at h and h/2 give a Richardson
estimate (4 D(h/2) - D(h))/3. Left and right second-order estimates must agree, and
so must the two widths, with a rounding-noise allowance. Up to eight quarter-width
steps are tried. At a domain boundary only, consistent one-sided estimates are tried.
A corner, jump, infinite slope or nonfinite propagated result is unavailable. Exact
inputs are not varied. A two-standard-deviation domain crossing reports NearLimit.
Inputs retain the plain function's domain; invalid standard deviations are rejected.
The result value remains the plain result, and the deviation is rounded once to T.
