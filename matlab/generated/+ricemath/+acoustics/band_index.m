function [result, err, state] = band_index(fraction, frequency, varargin)
% Band index at frequency in Hz.
% Usage: result = ricemath.acoustics.band_index(fraction, frequency)
% Input fraction: dimensionless.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_index', fraction, frequency, varargin{:});
end
