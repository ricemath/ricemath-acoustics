function result = allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Allowed duration.
% Usage: result = ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Input level: dB.
% Input criterion_level: dB.
% Input criterion_duration: s.
% Input exchange_rate: dB.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('allowed_duration', level, criterion_level, criterion_duration, exchange_rate);
end
