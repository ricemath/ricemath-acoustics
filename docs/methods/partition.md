# Methods of the functions of `partition`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## mass_law_normal

Transmission loss of a limp wall at normal incidence, dB.

Equation: TL0 = 10 log10(1 + a^2), a = pi f m / Z (m surface mass kg/m^2, f Hz, Z rayl).

Derivation: the starting equation is the transmission coefficient of a limp wall, tau(theta) = 1 / (1 + (a cos theta)^2). At theta = 0, TL0 = -10 log10(tau) = 10 log10(1 + a^2).

Steps: a = (pi f) m / Z; for a <= 1 TL0 = (10 / ln 10) ln1p(a a); for a > 1 TL0 = 20 log10(a) + (10 / ln 10) ln1p(1/a^2). Both forms keep a small TL0 accurate.

Range and errors: inputs finite and > 0; NoValue when a or the result is not finite.

Source: derived here from the stated transmission coefficient.

## mass_law_diffuse

Transmission loss of a limp wall in a diffuse field with a limit angle, dB.

Equation: TL = -10 log10(tau), tau = ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (a^2 sin^2 theta_l).

Derivation: the starting equation is tau(theta) = 1 / (1 + (a cos theta)^2). The diffuse average with weight sin theta cos theta from 0 to theta_l is tau = int tau(theta) sin theta cos theta d theta / int sin theta cos theta d theta. The denominator is sin^2(theta_l) / 2. With int sin theta cos theta / (1 + a^2 cos^2 theta) d theta = -ln(1 + a^2 cos^2 theta) / (2 a^2), the numerator is ln((1 + a^2) / (1 + a^2 cos^2 theta_l)) / (2 a^2). The quotient is the equation above.

Steps: x = a sin theta_l; y = a cos theta_l; q = x x; if q is below the smallest positive value tau = 1 (TL 0); else u = q / (1 + y y), tau = ln1p(u) / q; TL = -10 log10(tau).

Range and errors: limit_angle finite, > 0 and <= pi/2 (InvalidInput `limit_angle`); NoValue for a non-finite a, q or result.

Source: derived here from the stated transmission coefficient.

## critical_frequency

Critical (coincidence) frequency of a thin plate, Hz.

Equation: fc = c^2 / (2 pi h) sqrt( 12 rho (1 - nu^2) / E ).

Derivation: the starting equation is the bending wave of a thin plate, B k^4 = rho h omega^2, with the bending stiffness B = E h^3 / (12 (1 - nu^2)). Coincidence is k = omega / c in the fluid, so B omega^4 / c^4 = rho h omega^2 and omega^2 = rho h c^4 / B = 12 rho (1 - nu^2) c^4 / (E h^2). Then fc = omega / (2 pi).

Steps: w = 12 rho ((1 - nu)(1 + nu)) / E; fc = (c c) / ((2 pi) h) sqrt(w).

Range and errors: speed, thickness, young_modulus, density finite and > 0; poisson_ratio finite, 0 to below 1 (InvalidInput `poisson_ratio`).

Source: derived here from the stated thin-plate bending equation.
