function [result, err, state] = equivalent_level(pressures, reference, varargin)
% Equivalent pressure level in dB.
% Usage: result = ricemath.acoustics.equivalent_level(pressures, reference)
% Input pressures: real vector.
% Input reference: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'equivalent_level', pressures, reference, varargin{:});
end
