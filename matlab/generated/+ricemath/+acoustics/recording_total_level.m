function [result, err, state] = recording_total_level(weighting, samples, sample_rate, calibration, reference, varargin)
% Weighted total level of a recording in dB.
% Usage: result = ricemath.acoustics.recording_total_level(weighting, samples, sample_rate, calibration, reference)
% Input weighting: dimensionless.
% Input samples: real matrix.
% Input sample_rate: dimensionless.
% Input calibration: dimensionless.
% Input reference: dimensionless.
% Output: weighted total level in dB.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'recording_total_level', weighting, samples, sample_rate, calibration, reference, varargin{:});
end
