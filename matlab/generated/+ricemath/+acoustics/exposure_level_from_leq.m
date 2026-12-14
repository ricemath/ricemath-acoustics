function [result, err, state] = exposure_level_from_leq(leq, duration, varargin)
% Exposure level in dB from Leq and duration in seconds.
% Usage: result = ricemath.acoustics.exposure_level_from_leq(leq, duration)
% Input leq: dB.
% Input duration: s.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exposure_level_from_leq', leq, duration, varargin{:});
end
