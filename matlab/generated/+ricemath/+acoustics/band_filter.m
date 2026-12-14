function [result, err, state] = band_filter(fraction, index, order, sample_rate, varargin)
% Butterworth band-pass SOS; `sos_len` counts six-coefficient sections, out receives the written section count.
% Usage: result = ricemath.acoustics.band_filter(fraction, index, order, sample_rate)
% Input fraction: dimensionless scalar.
% Input index: dimensionless scalar.
% Input order: dimensionless scalar.
% Input sample_rate: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_filter', fraction, index, order, sample_rate, varargin{:});
end
