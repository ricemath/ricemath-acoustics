function [result, err, state] = weighting_filter(weighting, sample_rate, varargin)
% Weighting SOS; `sos_len` counts six-scalar rows; out receives the written row count.
% Usage: result = ricemath.acoustics.weighting_filter(weighting, sample_rate)
% Input weighting: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'weighting_filter', weighting, sample_rate, varargin{:});
end
