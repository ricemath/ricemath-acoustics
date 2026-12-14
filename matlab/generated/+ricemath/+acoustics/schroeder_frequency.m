function result = schroeder_frequency(reverberation_time, volume, speed)
% Schroeder frequency in Hz.
% Usage: result = ricemath.acoustics.schroeder_frequency(reverberation_time, volume, speed)
% Input reverberation_time: s.
% Input volume: m^3.
% Input speed: m/s.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('schroeder_frequency', reverberation_time, volume, speed);
end
