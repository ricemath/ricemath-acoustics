function [result, err, state] = exact_centre_frequency(fraction, index, varargin)
% Exact band centre in Hz.
% Usage: result = ricemath.acoustics.exact_centre_frequency(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exact_centre_frequency', fraction, index, varargin{:});
end
