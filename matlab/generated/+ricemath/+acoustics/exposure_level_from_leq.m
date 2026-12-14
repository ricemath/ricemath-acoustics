function result = exposure_level_from_leq(leq, duration)
% Exposure level in dB from Leq and duration in seconds.
% Usage: result = ricemath.acoustics.exposure_level_from_leq(leq, duration)
% Input leq: dB.
% Input duration: s.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('exposure_level_from_leq', leq, duration);
end
