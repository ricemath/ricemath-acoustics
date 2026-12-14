function result = eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)
% Eyring reverberation time in seconds for SI inputs.
% Usage: result = ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)
% Input volume: m^3.
% Input surface_area: m^2.
% Input mean_coefficient: dimensionless.
% Input speed: m/s.
% Input attenuation: 1/m.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('eyring_reverberation_time', volume, surface_area, mean_coefficient, speed, attenuation);
end
