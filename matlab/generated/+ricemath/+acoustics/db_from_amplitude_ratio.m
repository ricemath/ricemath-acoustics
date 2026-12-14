function [result, err, state] = db_from_amplitude_ratio(ratio, varargin)
% Amplitude-ratio level, in dB.
% Usage: result = ricemath.acoustics.db_from_amplitude_ratio(ratio)
% Input ratio: dimensionless.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'db_from_amplitude_ratio', ratio, varargin{:});
end
