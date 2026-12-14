function [result, err, state] = clarity(impulse, sample_rate, early_time, varargin)
% Clarity in dB at sample rate in Hz and early time in seconds.
% Usage: result = ricemath.acoustics.clarity(impulse, sample_rate, early_time)
% Input impulse: real vector.
% Input sample_rate: dimensionless scalar.
% Input early_time: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'clarity', impulse, sample_rate, early_time, varargin{:});
end
