function [result, err, state] = weighting_filter(weighting, sample_rate, varargin)
% Weighting SOS; `sos_len` counts six-scalar rows; out receives the written row count.
% Usage: result = ricemath.acoustics.weighting_filter(weighting, sample_rate)
% Input weighting: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'weighting_filter', weighting, sample_rate, varargin{:});
end
