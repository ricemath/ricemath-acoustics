function [result, err, state] = wavelength(speed, frequency, varargin)
% Wavelength at speed in m/s and frequency in Hz, in m.
% Usage: result = ricemath.acoustics.wavelength(speed, frequency)
% Input speed: m/s.
% Input frequency: Hz.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'wavelength', speed, frequency, varargin{:});
end
