function result = exact_centre_frequency(fraction, index)
% Exact band centre in Hz.
% Usage: result = ricemath.acoustics.exact_centre_frequency(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('exact_centre_frequency', fraction, index);
end
