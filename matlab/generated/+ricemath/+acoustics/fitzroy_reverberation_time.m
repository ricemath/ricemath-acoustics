function [result, err, state] = fitzroy_reverberation_time(volume, areas, coefficients, speed, varargin)
% Fitzroy time in seconds; areas and coefficients each require exactly three elements.
% Usage: result = ricemath.acoustics.fitzroy_reverberation_time(volume, areas, coefficients, speed)
% Input volume: dimensionless scalar.
% Input areas: real vector.
% Input coefficients: real vector.
% Input speed: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'fitzroy_reverberation_time', volume, areas, coefficients, speed, varargin{:});
end
