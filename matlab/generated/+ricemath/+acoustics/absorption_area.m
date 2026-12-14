function [result, err, state] = absorption_area(areas, coefficients, varargin)
% Absorption area in square metres.
% Usage: result = ricemath.acoustics.absorption_area(areas, coefficients)
% Input areas: real vector.
% Input coefficients: real vector.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'absorption_area', areas, coefficients, varargin{:});
end
