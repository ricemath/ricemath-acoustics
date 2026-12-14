function result = daily_exposure_level(levels, durations, reference_duration)
% Daily exposure in dB; durations share one time unit.
% Usage: result = ricemath.acoustics.daily_exposure_level(levels, durations, reference_duration)
% Input levels: real vector.
% Input durations: real vector.
% Input reference_duration: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('daily_exposure_level', levels, durations, reference_duration);
end
