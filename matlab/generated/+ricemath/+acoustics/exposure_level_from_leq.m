function [result, err, state] = exposure_level_from_leq(leq, duration, varargin)
% Exposure level in dB from Leq and duration in seconds.
% Usage: result = ricemath.acoustics.exposure_level_from_leq(leq, duration)
% Input leq: dB.
% Input duration: s.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'exposure_level_from_leq', leq, duration, varargin{:});
end
