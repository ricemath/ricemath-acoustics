function [result, err, state] = allowed_duration(level, criterion_level, criterion_duration, exchange_rate, varargin)
% Allowed duration.
% Usage: result = ricemath.acoustics.allowed_duration(level, criterion_level, criterion_duration, exchange_rate)
% Input level: dB.
% Input criterion_level: dB.
% Input criterion_duration: s.
% Input exchange_rate: dB.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'allowed_duration', level, criterion_level, criterion_duration, exchange_rate, varargin{:});
end
