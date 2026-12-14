function result = exposure_level(pressures, sample_rate, reference)
% Exposure level in dB at sample rate in Hz.
% Usage: result = ricemath.acoustics.exposure_level(pressures, sample_rate, reference)
% Input pressures: real vector.
% Input sample_rate: dimensionless scalar.
% Input reference: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('exposure_level', pressures, sample_rate, reference);
end
