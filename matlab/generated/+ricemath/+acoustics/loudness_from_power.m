function [result, err, state] = loudness_from_power(power, varargin)
% Loudness in LUFS from a weighted power.
% Usage: result = ricemath.acoustics.loudness_from_power(power)
% Input power: dimensionless.
% Singleton expansion; empty single selects f32 without rounding integers.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'loudness_from_power', power, varargin{:});
end
