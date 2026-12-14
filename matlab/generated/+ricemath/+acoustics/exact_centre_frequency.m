function [result, err, state] = exact_centre_frequency(fraction, index, varargin)
% Exact band centre in Hz.
% Usage: result = ricemath.acoustics.exact_centre_frequency(fraction, index)
% Input fraction: dimensionless.
% Input index: dimensionless.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exact_centre_frequency', fraction, index, varargin{:});
end
