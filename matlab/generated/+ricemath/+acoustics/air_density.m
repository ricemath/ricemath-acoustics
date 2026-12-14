function [result, err, state] = air_density(temperature, pressure, varargin)
% Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
% Usage: result = ricemath.acoustics.air_density(temperature, pressure)
% Input temperature: K.
% Input pressure: Pa.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'air_density', temperature, pressure, varargin{:});
end
