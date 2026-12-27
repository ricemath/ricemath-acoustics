function [result, err, state] = programme_loudness(layout, samples, sample_rate, varargin)
% Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.
% Usage: result = ricemath.acoustics.programme_loudness(layout, samples, sample_rate)
% Input layout: dimensionless.
% Input samples: real matrix.
% Input sample_rate: dimensionless.
% samples: one column for each channel of the layout.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'programme_loudness', layout, samples, sample_rate, varargin{:});
end
