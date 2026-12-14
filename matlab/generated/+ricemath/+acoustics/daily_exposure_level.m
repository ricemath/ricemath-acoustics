function [result, err, state] = daily_exposure_level(levels, durations, reference_duration, varargin)
% Daily exposure in dB; durations share one time unit.
% Usage: result = ricemath.acoustics.daily_exposure_level(levels, durations, reference_duration)
% Input levels: real vector.
% Input durations: real vector.
% Input reference_duration: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'daily_exposure_level', levels, durations, reference_duration, varargin{:});
end
