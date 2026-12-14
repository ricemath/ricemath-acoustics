function [result, err, state] = mass_law_diffuse(surface_mass, frequency, impedance, limit_angle, varargin)
% Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
% Usage: result = ricemath.acoustics.mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)
% Input surface_mass: kg/m^2.
% Input frequency: Hz.
% Input impedance: rayl.
% Input limit_angle: radians.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'mass_law_diffuse', surface_mass, frequency, impedance, limit_angle, varargin{:});
end
