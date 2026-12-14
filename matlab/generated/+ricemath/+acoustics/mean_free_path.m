function [result, err, state] = mean_free_path(volume, area, varargin)
% Mean free path; SI units.
% Usage: result = ricemath.acoustics.mean_free_path(volume, area)
% Input volume: m^3.
% Input area: m^2.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'mean_free_path', volume, area, varargin{:});
end
