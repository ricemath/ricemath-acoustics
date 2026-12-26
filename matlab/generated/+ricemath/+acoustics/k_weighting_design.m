function [result, err, state] = k_weighting_design(sample_rate, varargin)
% K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.
% Usage: result = ricemath.acoustics.k_weighting_design(sample_rate)
% Input sample_rate: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'k_weighting_design', sample_rate, varargin{:});
end
