function [result, err, state] = millington_reverberation_time(volume, areas, coefficients, speed, attenuation, varargin)
% Millington reverberation time in seconds for SI inputs.
% Usage: result = ricemath.acoustics.millington_reverberation_time(volume, areas, coefficients, speed, attenuation)
% Input volume: dimensionless scalar.
% Input areas: real vector.
% Input coefficients: real vector.
% Input speed: dimensionless scalar.
% Input attenuation: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'millington_reverberation_time', volume, areas, coefficients, speed, attenuation, varargin{:});
end
