function result = allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Allowed duration.
% Usage: result = ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Inputs: level, criterion_level, criterion_duration, exchange_rate. Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units as above.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('allowed_duration', level, criterion_level, criterion_duration, exchange_rate);
end
