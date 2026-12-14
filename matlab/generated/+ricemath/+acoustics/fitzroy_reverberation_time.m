function [result, err, state] = fitzroy_reverberation_time(volume, areas, coefficients, speed, varargin)
% Fitzroy time in seconds; areas and coefficients each require exactly three elements.
% Usage: result = ricemath.acoustics.fitzroy_reverberation_time(volume, areas, coefficients, speed)
% Input volume: dimensionless scalar.
% Input areas: real vector.
% Input coefficients: real vector.
% Input speed: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'fitzroy_reverberation_time', volume, areas, coefficients, speed, varargin{:});
end
