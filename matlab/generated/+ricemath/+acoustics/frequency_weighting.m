function [result, err, state] = frequency_weighting(weighting, frequency, varargin)
% Selected frequency weighting in dB.
% Usage: result = ricemath.acoustics.frequency_weighting(weighting, frequency)
% Input weighting: dimensionless.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'frequency_weighting', weighting, frequency, varargin{:});
end
