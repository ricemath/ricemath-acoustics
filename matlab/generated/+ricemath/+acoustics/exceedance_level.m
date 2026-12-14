function result = exceedance_level(levels, percent)
% Exceedance level in dB; valid inputs sort levels largest first.
% Usage: result = ricemath.acoustics.exceedance_level(levels, percent)
% Input levels: real vector.
% Input percent: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('exceedance_level', levels, percent);
end
