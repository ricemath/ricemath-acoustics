function [result, err, state] = band_bank_design(fraction, first_index, order, sample_rate, band_count, varargin)
% Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.
% Usage: result = ricemath.acoustics.band_bank_design(fraction, first_index, order, sample_rate, band_count)
% Input fraction: dimensionless.
% Input first_index: dimensionless.
% Input order: dimensionless.
% Input sample_rate: dimensionless.
% Input band_count: dimensionless.
% Output sos: band_count*order rows of six scalars.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_bank_design', fraction, first_index, order, sample_rate, band_count, varargin{:});
end
