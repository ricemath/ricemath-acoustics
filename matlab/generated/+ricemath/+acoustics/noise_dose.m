function [result, err, state] = noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold, varargin)
% Noise dose in percent; durations share one time unit.
% Usage: result = ricemath.acoustics.noise_dose(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)
% Input levels: real vector.
% Input durations: real vector.
% Input criterion_level: dimensionless scalar.
% Input criterion_duration: dimensionless scalar.
% Input exchange_rate: dimensionless scalar.
% Input threshold: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'noise_dose', levels, durations, criterion_level, criterion_duration, exchange_rate, threshold, varargin{:});
end
