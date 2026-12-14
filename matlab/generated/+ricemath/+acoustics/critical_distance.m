function [result, err, state] = critical_distance(directivity, room_constant, varargin)
% Critical distance in metres.
% Usage: result = ricemath.acoustics.critical_distance(directivity, room_constant)
% Input directivity: dimensionless.
% Input room_constant: m^2.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'critical_distance', directivity, room_constant, varargin{:});
end
