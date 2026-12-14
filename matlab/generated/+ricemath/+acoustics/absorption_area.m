function [result, err, state] = absorption_area(areas, coefficients, varargin)
% Absorption area in square metres.
% Usage: result = ricemath.acoustics.absorption_area(areas, coefficients)
% Input areas: real vector.
% Input coefficients: real vector.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'absorption_area', areas, coefficients, varargin{:});
end
