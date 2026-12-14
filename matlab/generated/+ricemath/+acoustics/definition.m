function [result, err, state] = definition(impulse, sample_rate, early_time, varargin)
% Early energy fraction at sample rate in Hz and early time in seconds.
% Usage: result = ricemath.acoustics.definition(impulse, sample_rate, early_time)
% Input impulse: real vector.
% Input sample_rate: dimensionless scalar.
% Input early_time: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'definition', impulse, sample_rate, early_time, varargin{:});
end
