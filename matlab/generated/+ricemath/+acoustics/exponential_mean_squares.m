function [result, err, state] = exponential_mean_squares(pressures, sample_rate, time_constant, varargin)
% Exponential mean squares; writes `pressures_len` slots, preserves later slots; time constant in seconds.
% Usage: result = ricemath.acoustics.exponential_mean_squares(pressures, sample_rate, time_constant)
% Input pressures: real vector.
% Input sample_rate: dimensionless scalar.
% Input time_constant: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exponential_mean_squares', pressures, sample_rate, time_constant, varargin{:});
end
