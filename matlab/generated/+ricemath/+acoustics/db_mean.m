function [result, err, state] = db_mean(levels, varargin)
% The energy mean of levels, in dB.
% Usage: result = ricemath.acoustics.db_mean(levels)
% Input levels: real vector.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'db_mean', levels, varargin{:});
end
