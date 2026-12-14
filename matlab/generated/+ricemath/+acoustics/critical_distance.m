function [result, err, state] = critical_distance(directivity, room_constant, varargin)
% Critical distance in metres.
% Usage: result = ricemath.acoustics.critical_distance(directivity, room_constant)
% Input directivity: dimensionless.
% Input room_constant: m^2.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'critical_distance', directivity, room_constant, varargin{:});
end
