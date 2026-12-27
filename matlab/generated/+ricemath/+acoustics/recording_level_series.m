function [result, err, state] = recording_level_series(weighting, samples, sample_rate, calibration, reference, time_constant, varargin)
% Time-weighted level series of a recording in dB; writes `out_len` slots.
% Usage: result = ricemath.acoustics.recording_level_series(weighting, samples, sample_rate, calibration, reference, time_constant)
% Input weighting: dimensionless.
% Input samples: real matrix.
% Input sample_rate: dimensionless.
% Input calibration: dimensionless.
% Input reference: dimensionless.
% Input time_constant: dimensionless.
% Output: one level in dB for each sample.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'recording_level_series', weighting, samples, sample_rate, calibration, reference, time_constant, varargin{:});
end
