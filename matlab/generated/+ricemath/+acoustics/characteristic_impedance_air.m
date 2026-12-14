function result = characteristic_impedance_air(temperature, pressure)
% Dry-air impedance at temperature in K and pressure in Pa, in rayl.
% Usage: result = ricemath.acoustics.characteristic_impedance_air(temperature, pressure)
% Input temperature: K.
% Input pressure: Pa.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('characteristic_impedance_air', temperature, pressure);
end
