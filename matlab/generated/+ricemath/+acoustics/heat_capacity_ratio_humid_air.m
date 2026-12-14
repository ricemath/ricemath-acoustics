function [result, err, state] = heat_capacity_ratio_humid_air(vapour_fraction, varargin)
% Humid-air heat capacity ratio.
% Usage: result = ricemath.acoustics.heat_capacity_ratio_humid_air(vapour_fraction)
% Input vapour_fraction: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'heat_capacity_ratio_humid_air', vapour_fraction, varargin{:});
end
