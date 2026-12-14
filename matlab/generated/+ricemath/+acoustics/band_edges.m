function result = band_edges(fraction, index)
% Band edges and centre in Hz.
% Usage: result = ricemath.acoustics.band_edges(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: struct fields lower, centre, upper (Hz); units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('band_edges', fraction, index);
end
