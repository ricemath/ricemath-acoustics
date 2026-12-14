function [result, err, state] = frequency_weighting(weighting, frequency, varargin)
% Selected frequency weighting in dB.
% Usage: result = ricemath.acoustics.frequency_weighting(weighting, frequency)
% Input weighting: dimensionless.
% Input frequency: Hz.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'frequency_weighting', weighting, frequency, varargin{:});
end
