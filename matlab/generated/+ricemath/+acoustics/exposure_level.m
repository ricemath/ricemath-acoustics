function [result, err, state] = exposure_level(pressures, sample_rate, reference, varargin)
% Exposure level in dB at sample rate in Hz.
% Usage: result = ricemath.acoustics.exposure_level(pressures, sample_rate, reference)
% Input pressures: real vector.
% Input sample_rate: dimensionless scalar.
% Input reference: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exposure_level', pressures, sample_rate, reference, varargin{:});
end
