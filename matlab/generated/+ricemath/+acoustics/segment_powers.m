function [result, err, state] = segment_powers(samples, weights, sample_rate, state, varargin)
% Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.
% Usage: result = ricemath.acoustics.segment_powers(samples, weights, sample_rate, state)
% Input samples: real matrix.
% Input weights: dimensionless.
% Input sample_rate: dimensionless.
% Input state: real matrix.
% samples: one column for each channel; use [powers, err, state] to continue.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'segment_powers', samples, weights, sample_rate, state, varargin{:});
end
