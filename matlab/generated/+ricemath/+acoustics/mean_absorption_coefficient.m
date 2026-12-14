function [result, err, state] = mean_absorption_coefficient(areas, coefficients, varargin)
% Area-weighted absorption coefficient, dimensionless.
% Usage: result = ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)
% Input areas: real vector.
% Input coefficients: real vector.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'mean_absorption_coefficient', areas, coefficients, varargin{:});
end
