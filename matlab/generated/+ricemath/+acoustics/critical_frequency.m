function result = critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
% Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
% Usage: result = ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
% Input speed: m/s.
% Input thickness: m.
% Input young_modulus: Pa.
% Input density: kg/m^3.
% Input poisson_ratio: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('critical_frequency', speed, thickness, young_modulus, density, poisson_ratio);
end
