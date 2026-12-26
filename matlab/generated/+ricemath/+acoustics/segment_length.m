function [result, err, state] = segment_length(sample_rate, varargin)
% Samples in one 100 ms segment.
% Usage: result = ricemath.acoustics.segment_length(sample_rate)
% Input sample_rate: dimensionless.
% Singleton expansion; empty single selects f32 without rounding integers.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'segment_length', sample_rate, varargin{:});
end
