function result = air_density(temperature, pressure)
% Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
% Usage: result = ricemath.acoustics.air_density(temperature, pressure)
% Input temperature: K.
% Input pressure: Pa.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('air_density', temperature, pressure);
end
