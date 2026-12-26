function [result, err, state] = level_sum_and_distance(levels, reference_distance, distance, varargin)
% Level of several sources together at a distance, in one record, in dB.
% Usage: result = ricemath.acoustics.level_sum_and_distance(levels, reference_distance, distance)
% Input levels: real vector.
% Input reference_distance: dimensionless scalar.
% Input distance: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'level_sum_and_distance', levels, reference_distance, distance, varargin{:});
end
