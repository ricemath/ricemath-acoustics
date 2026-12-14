function result = molar_mass_humid_air(vapour_fraction)
% Humid-air molar mass in kg/mol.
% Usage: result = ricemath.acoustics.molar_mass_humid_air(vapour_fraction)
% Input vapour_fraction: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('molar_mass_humid_air', vapour_fraction);
end
