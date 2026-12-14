function [result, err, state] = molar_mass_humid_air(vapour_fraction, varargin)
% Humid-air molar mass in kg/mol.
% Usage: result = ricemath.acoustics.molar_mass_humid_air(vapour_fraction)
% Input vapour_fraction: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'molar_mass_humid_air', vapour_fraction, varargin{:});
end
