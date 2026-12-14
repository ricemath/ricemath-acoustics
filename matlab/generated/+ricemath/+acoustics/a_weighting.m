function result = a_weighting(frequency)
% A frequency weighting in dB.
% Usage: result = ricemath.acoustics.a_weighting(frequency)
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('a_weighting', frequency);
end
