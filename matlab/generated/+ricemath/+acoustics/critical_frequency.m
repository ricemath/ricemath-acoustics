function [result, err, state] = critical_frequency(speed, thickness, young_modulus, density, poisson_ratio, varargin)
% Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
% Usage: result = ricemath.acoustics.critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)
% Input speed: m/s.
% Input thickness: m.
% Input young_modulus: Pa.
% Input density: kg/m^3.
% Input poisson_ratio: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'critical_frequency', speed, thickness, young_modulus, density, poisson_ratio, varargin{:});
end
