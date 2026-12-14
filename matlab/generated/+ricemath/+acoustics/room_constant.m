function [result, err, state] = room_constant(absorption_area, mean_coefficient, varargin)
% Room constant in square metres.
% Usage: result = ricemath.acoustics.room_constant(absorption_area, mean_coefficient)
% Input absorption_area: m^2.
% Input mean_coefficient: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'room_constant', absorption_area, mean_coefficient, varargin{:});
end
