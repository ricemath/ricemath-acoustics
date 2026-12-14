function result = speed_of_sound_humid_air(temperature, vapour_fraction)
% Humid-air speed in m/s at temperature in K.
% Usage: result = ricemath.acoustics.speed_of_sound_humid_air(temperature, vapour_fraction)
% Input temperature: K.
% Input vapour_fraction: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('speed_of_sound_humid_air', temperature, vapour_fraction);
end
