function [result, err, state] = calibration_level_u(calibration, calibration_u, varargin)
% Calibration factor uncertainty in dB, first order.
% Usage: result = ricemath.acoustics.calibration_level_u(calibration, calibration_u)
% Input calibration: dimensionless.
% Input calibration_u: dimensionless.
% Singleton expansion; empty single selects f32 without rounding integers.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'calibration_level_u', calibration, calibration_u, varargin{:});
end
