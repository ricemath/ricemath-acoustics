function [result, err, state] = speed_of_sound_air(temperature, varargin)
% Dry-air sound speed at temperature in K, in m/s.
% Usage: result = ricemath.acoustics.speed_of_sound_air(temperature)
% Input temperature: K.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'speed_of_sound_air', temperature, varargin{:});
end
