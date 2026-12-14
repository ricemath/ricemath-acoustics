function [result, err, state] = eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation, varargin)
% Eyring mean absorption coefficient, dimensionless.
% Usage: result = ricemath.acoustics.eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)
% Input volume: m^3.
% Input surface_area: m^2.
% Input reverberation_time: s.
% Input speed: m/s.
% Input attenuation: 1/m.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'eyring_mean_coefficient', volume, surface_area, reverberation_time, speed, attenuation, varargin{:});
end
