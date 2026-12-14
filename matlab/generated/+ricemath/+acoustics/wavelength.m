function result = wavelength(speed, frequency)
% Wavelength at speed in m/s and frequency in Hz, in m.
% Usage: result = ricemath.acoustics.wavelength(speed, frequency)
% Input speed: m/s.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('wavelength', speed, frequency);
end
