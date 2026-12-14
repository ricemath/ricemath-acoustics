function [result, err, state] = exponential_mean_squares(pressures, sample_rate, time_constant, varargin)
% Exponential mean squares; writes `pressures_len` slots, preserves later slots; time constant in seconds.
% Usage: result = ricemath.acoustics.exponential_mean_squares(pressures, sample_rate, time_constant)
% Input pressures: real vector.
% Input sample_rate: dimensionless scalar.
% Input time_constant: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exponential_mean_squares', pressures, sample_rate, time_constant, varargin{:});
end
