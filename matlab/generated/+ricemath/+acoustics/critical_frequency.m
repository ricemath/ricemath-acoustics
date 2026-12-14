function result = critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
% Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
% Usage: result = ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
% Inputs: speed, thickness, young_modulus, density, poisson_ratio. Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units as above.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('critical_frequency', speed, thickness, young_modulus, density, poisson_ratio);
end
