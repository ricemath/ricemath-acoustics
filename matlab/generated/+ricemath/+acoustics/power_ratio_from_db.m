function [result, err, state] = power_ratio_from_db(level, varargin)
% Power ratio from a level in dB, dimensionless.
% Usage: result = ricemath.acoustics.power_ratio_from_db(level)
% Input level: dB.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'power_ratio_from_db', level, varargin{:});
end
