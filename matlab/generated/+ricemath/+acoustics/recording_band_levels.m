function [result, err, state] = recording_band_levels(fraction, first_index, order, samples, sample_rate, calibration, reference, band_count, varargin)
% Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.
% Usage: result = ricemath.acoustics.recording_band_levels(fraction, first_index, order, samples, sample_rate, calibration, reference, band_count)
% Input fraction: dimensionless.
% Input first_index: dimensionless.
% Input order: dimensionless.
% Input samples: real matrix.
% Input sample_rate: dimensionless.
% Input calibration: dimensionless.
% Input reference: dimensionless.
% Input band_count: dimensionless.
% Output: one level in dB per band.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'recording_band_levels', fraction, first_index, order, samples, sample_rate, calibration, reference, band_count, varargin{:});
end
