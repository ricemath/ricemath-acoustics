function [result, err, state] = highest_band_index(fraction, sample_rate, varargin)
% Highest octave-fraction band index that the sample rate can give.
% Usage: result = ricemath.acoustics.highest_band_index(fraction, sample_rate)
% Input fraction: dimensionless.
% Input sample_rate: dimensionless.
% Singleton expansion; empty single selects f32 without rounding integers.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'highest_band_index', fraction, sample_rate, varargin{:});
end
