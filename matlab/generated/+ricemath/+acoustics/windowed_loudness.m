function [result, err, state] = windowed_loudness(segments, window, varargin)
% Loudness of sliding windows of segments in LUFS; `written` receives the count.
% Usage: result = ricemath.acoustics.windowed_loudness(segments, window)
% Input segments: real vector.
% Input window: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'windowed_loudness', segments, window, varargin{:});
end
