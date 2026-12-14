function result = sos_response_db(sos, frequency, sample_rate)
% SOS response in dB; `sos_len` counts six-scalar rows.
% Usage: result = ricemath.acoustics.sos_response_db(sos, frequency, sample_rate)
% Input sos: real matrix.
% Input frequency: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('sos_response_db', sos, frequency, sample_rate);
end
