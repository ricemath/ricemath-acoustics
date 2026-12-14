function [result, err, state] = band_edges(fraction, index, varargin)
% Band edges and centre in Hz.
% Usage: result = ricemath.acoustics.band_edges(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Real arrays, with singleton expansion.
% Outputs: struct fields lower, centre, upper (Hz); units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_edges', fraction, index, varargin{:});
end
