function [result, err, state] = db_from_amplitude_ratio(ratio, varargin)
% Amplitude-ratio level, in dB.
% Usage: result = ricemath.acoustics.db_from_amplitude_ratio(ratio)
% Input ratio: dimensionless.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'db_from_amplitude_ratio', ratio, varargin{:});
end
