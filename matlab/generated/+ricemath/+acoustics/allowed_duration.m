function [result, err, state] = allowed_duration(level, criterion_level, criterion_duration, exchange_rate, varargin)
% Allowed duration.
% Usage: result = ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Input level: dB.
% Input criterion_level: dB.
% Input criterion_duration: s.
% Input exchange_rate: dB.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'allowed_duration', level, criterion_level, criterion_duration, exchange_rate, varargin{:});
end
