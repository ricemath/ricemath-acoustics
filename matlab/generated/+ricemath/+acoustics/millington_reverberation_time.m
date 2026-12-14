function [result, err, state] = millington_reverberation_time(volume, areas, coefficients, speed, attenuation, varargin)
% Millington reverberation time in seconds for SI inputs.
% Usage: result = ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)
% Input volume: dimensionless scalar.
% Input areas: real vector.
% Input coefficients: real vector.
% Input speed: dimensionless scalar.
% Input attenuation: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'millington_reverberation_time', volume, areas, coefficients, speed, attenuation, varargin{:});
end
