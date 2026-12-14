function [result, err, state] = heat_capacity_ratio_humid_air(vapour_fraction, varargin)
% Humid-air heat capacity ratio.
% Usage: result = ricemath.acoustics.heat_capacity_ratio_humid_air(vapour_fraction)
% Input vapour_fraction: dimensionless.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'heat_capacity_ratio_humid_air', vapour_fraction, varargin{:});
end
