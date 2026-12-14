function result = mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)
% Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
% Usage: result = ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)
% Input surface_mass: kg/m^2.
% Input frequency: Hz.
% Input impedance: rayl.
% Input limit_angle: radians.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('mass_law_diffuse', surface_mass, frequency, impedance, limit_angle);
end
