function [result, err, state] = short_term_loudness_series(segments, varargin)
% Short-term loudness series in LUFS; `written` receives the count.
% Usage: result = ricemath.acoustics.short_term_loudness_series(segments)
% Input segments: real vector.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'short_term_loudness_series', segments, varargin{:});
end
