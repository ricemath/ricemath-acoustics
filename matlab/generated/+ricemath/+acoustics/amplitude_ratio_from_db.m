function [result, err, state] = amplitude_ratio_from_db(level, varargin)
% Amplitude ratio from a level in dB, dimensionless.
% Usage: result = ricemath.acoustics.amplitude_ratio_from_db(level)
% Input level: dB.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'amplitude_ratio_from_db', level, varargin{:});
end
