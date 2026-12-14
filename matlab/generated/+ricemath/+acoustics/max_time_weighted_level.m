function [result, err, state] = max_time_weighted_level(pressures, sample_rate, time_constant, reference, varargin)
% Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.
% Usage: result = ricemath.acoustics.max_time_weighted_level(pressures, sample_rate, time_constant, reference)
% Input pressures: real vector.
% Input sample_rate: dimensionless scalar.
% Input time_constant: dimensionless scalar.
% Input reference: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'max_time_weighted_level', pressures, sample_rate, time_constant, reference, varargin{:});
end
