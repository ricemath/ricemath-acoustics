function [result, err, state] = calibration_factor(samples, known_rms, varargin)
% Calibration factor from samples to pascal, from the known RMS in pascal.
% Usage: result = ricemath.acoustics.calibration_factor(samples, known_rms)
% Input samples: real vector.
% Input known_rms: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'calibration_factor', samples, known_rms, varargin{:});
end
