function [result, err, state] = integrated_loudness(segments, varargin)
% Gated integrated loudness in LUFS.
% Usage: result = ricemath.acoustics.integrated_loudness(segments)
% Input segments: real vector.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'integrated_loudness', segments, varargin{:});
end
