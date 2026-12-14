function result = humid_air_density(temperature, pressure, vapour_fraction)
% Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
% Usage: result = ricemath.acoustics.humid_air_density(temperature, pressure, vapour_fraction)
% Input temperature: K.
% Input pressure: Pa.
% Input vapour_fraction: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('humid_air_density', temperature, pressure, vapour_fraction);
end
