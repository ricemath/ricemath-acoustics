function [result, err, state] = a_weighting(frequency, varargin)
% A frequency weighting in dB.
% Usage: result = ricemath.acoustics.a_weighting(frequency)
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'a_weighting', frequency, varargin{:});
end
