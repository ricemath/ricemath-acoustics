function [result, err, state] = centre_time(impulse, sample_rate, varargin)
% Energy-weighted centre time in seconds at sample rate in Hz.
% Usage: result = ricemath.acoustics.centre_time(impulse, sample_rate)
% Input impulse: real vector.
% Input sample_rate: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'centre_time', impulse, sample_rate, varargin{:});
end
