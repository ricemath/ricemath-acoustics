function [result, err, state] = humid_air_density(temperature, pressure, vapour_fraction, varargin)
% Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
% Usage: result = ricemath.acoustics.humid_air_density(temperature, pressure, vapour_fraction)
% Input temperature: K.
% Input pressure: Pa.
% Input vapour_fraction: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'humid_air_density', temperature, pressure, vapour_fraction, varargin{:});
end
