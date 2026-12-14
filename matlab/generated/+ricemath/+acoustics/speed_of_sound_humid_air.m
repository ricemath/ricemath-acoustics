function [result, err, state] = speed_of_sound_humid_air(temperature, vapour_fraction, varargin)
% Humid-air speed in m/s at temperature in K.
% Usage: result = ricemath.acoustics.speed_of_sound_humid_air(temperature, vapour_fraction)
% Input temperature: K.
% Input vapour_fraction: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'speed_of_sound_humid_air', temperature, vapour_fraction, varargin{:});
end
