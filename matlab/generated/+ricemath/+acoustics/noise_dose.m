function result = noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)
% Noise dose in percent; durations share one time unit.
% Usage: result = ricemath.acoustics.noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)
% Input levels: real vector.
% Input durations: real vector.
% Input criterion_level: dimensionless scalar.
% Input criterion_duration: dimensionless scalar.
% Input exchange_rate: dimensionless scalar.
% Input threshold: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('noise_dose', levels, durations, criterion_level, criterion_duration, exchange_rate, threshold);
end
