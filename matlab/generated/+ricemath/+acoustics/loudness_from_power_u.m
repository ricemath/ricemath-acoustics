function [result, err, state] = loudness_from_power_u(power, power_u, varargin)
% Loudness uncertainty in LU from a power and its uncertainty.
% Usage: result = ricemath.acoustics.loudness_from_power_u(power, power_u)
% Input power: dimensionless.
% Input power_u: dimensionless.
% Singleton expansion; empty single selects f32 without rounding integers.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'loudness_from_power_u', power, power_u, varargin{:});
end
