function [result, err, state] = momentary_loudness_series(segments, varargin)
% Momentary loudness series in LUFS; `written` receives the count.
% Usage: result = ricemath.acoustics.momentary_loudness_series(segments)
% Input segments: real vector.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'momentary_loudness_series', segments, varargin{:});
end
