function [result, err, state] = band_index(fraction, frequency, varargin)
% Band index at frequency in Hz.
% Usage: result = ricemath.acoustics.band_index(fraction, frequency)
% Input fraction: dimensionless.
% Input frequency: Hz.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_index', fraction, frequency, varargin{:});
end
