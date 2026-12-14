function [result, err, state] = sos_response_db(sos, frequency, sample_rate, varargin)
% SOS response in dB; `sos_len` counts six-scalar rows.
% Usage: result = ricemath.acoustics.sos_response_db(sos, frequency, sample_rate)
% Input sos: real matrix.
% Input frequency: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'sos_response_db', sos, frequency, sample_rate, varargin{:});
end
