function [result, err, state] = sos_response_db(sos, frequency, sample_rate, varargin)
% SOS response in dB; `sos_len` counts six-scalar rows.
% Usage: result = ricemath.acoustics.sos_response_db(sos, frequency, sample_rate)
% Input sos: real matrix.
% Input frequency: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'sos_response_db', sos, frequency, sample_rate, varargin{:});
end
