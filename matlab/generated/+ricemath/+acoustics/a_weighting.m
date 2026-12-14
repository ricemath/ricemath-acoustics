function [result, err, state] = a_weighting(frequency, varargin)
% A frequency weighting in dB.
% Usage: result = ricemath.acoustics.a_weighting(frequency)
% Input frequency: Hz.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'a_weighting', frequency, varargin{:});
end
