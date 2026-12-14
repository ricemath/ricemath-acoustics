function [result, err, state] = mode_count(volume, area, edge_length, frequency, speed, varargin)
% Cumulative room mode count, dimensionless.
% Usage: result = ricemath.acoustics.mode_count(volume, area, edge_length, frequency, speed)
% Input volume: m^3.
% Input area: m^2.
% Input edge_length: m.
% Input frequency: Hz.
% Input speed: m/s.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'mode_count', volume, area, edge_length, frequency, speed, varargin{:});
end
