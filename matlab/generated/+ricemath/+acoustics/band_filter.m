function result = band_filter(fraction, index, order, sample_rate)
% Butterworth band-pass SOS; `sos_len` counts six-coefficient sections, out receives the written section count.
% Usage: result = ricemath.acoustics.band_filter(fraction, index, order, sample_rate)
% Input fraction: dimensionless scalar.
% Input index: dimensionless scalar.
% Input order: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('band_filter', fraction, index, order, sample_rate);
end
