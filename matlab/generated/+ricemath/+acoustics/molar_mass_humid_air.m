function [result, err, state] = molar_mass_humid_air(vapour_fraction, varargin)
% Humid-air molar mass in kg/mol.
% Usage: result = ricemath.acoustics.molar_mass_humid_air(vapour_fraction)
% Input vapour_fraction: dimensionless.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'molar_mass_humid_air', vapour_fraction, varargin{:});
end
