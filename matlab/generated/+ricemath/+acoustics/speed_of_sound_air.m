function [result, err, state] = speed_of_sound_air(temperature, varargin)
% Dry-air sound speed at temperature in K, in m/s.
% Usage: result = ricemath.acoustics.speed_of_sound_air(temperature)
% Input temperature: K.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'speed_of_sound_air', temperature, varargin{:});
end
