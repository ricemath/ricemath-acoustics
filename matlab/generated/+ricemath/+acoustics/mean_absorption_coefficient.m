function [result, err, state] = mean_absorption_coefficient(areas, coefficients, varargin)
% Area-weighted absorption coefficient, dimensionless.
% Usage: result = ricemath.acoustics.mean_absorption_coefficient(areas, coefficients)
% Input areas: real vector.
% Input coefficients: real vector.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'mean_absorption_coefficient', areas, coefficients, varargin{:});
end
