function [result, err, state] = characteristic_impedance_air(temperature, pressure, varargin)
% Dry-air impedance at temperature in K and pressure in Pa, in rayl.
% Usage: result = ricemath.acoustics.characteristic_impedance_air(temperature, pressure)
% Input temperature: K.
% Input pressure: Pa.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'characteristic_impedance_air', temperature, pressure, varargin{:});
end
