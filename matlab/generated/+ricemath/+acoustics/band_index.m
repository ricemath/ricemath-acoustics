function result = band_index(fraction, frequency)
% Band index at frequency in Hz.
% Usage: result = ricemath.acoustics.band_index(fraction, frequency)
% Input fraction: dimensionless.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('band_index', fraction, frequency);
end
