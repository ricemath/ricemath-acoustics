function [result, err, state] = band_edges(fraction, index, varargin)
% Band edges and centre in Hz.
% Usage: result = ricemath.acoustics.band_edges(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: struct fields lower, centre, upper (Hz); units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_edges', fraction, index, varargin{:});
end
