function [result, err, state] = weighted_total_level(weighting, fraction, first_index, band_levels, varargin)
% Weighted total level in dB.
% Usage: result = ricemath.acoustics.weighted_total_level(weighting, fraction, first_index, band_levels)
% Input weighting: dimensionless scalar.
% Input fraction: dimensionless scalar.
% Input first_index: dimensionless scalar.
% Input band_levels: real vector.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'weighted_total_level', weighting, fraction, first_index, band_levels, varargin{:});
end
