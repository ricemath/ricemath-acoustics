function [result, err, state] = direct_reverberant_level(power_level, directivity, distance, room_constant, varargin)
% Direct and reverberant sound level in dB.
% Usage: result = ricemath.acoustics.direct_reverberant_level(power_level, directivity, distance, room_constant)
% Input power_level: dB.
% Input directivity: dimensionless.
% Input distance: m.
% Input room_constant: m^2.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'direct_reverberant_level', power_level, directivity, distance, room_constant, varargin{:});
end
