function [result, err, state] = wavelength(speed, frequency, varargin)
% Wavelength at speed in m/s and frequency in Hz, in m.
% Usage: result = ricemath.acoustics.wavelength(speed, frequency)
% Input speed: m/s.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'wavelength', speed, frequency, varargin{:});
end
