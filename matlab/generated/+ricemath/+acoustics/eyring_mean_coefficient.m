function result = eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)
% Eyring mean absorption coefficient, dimensionless.
% Usage: result = ricemath.acoustics.eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)
% Inputs: volume, surface_area, reverberation_time, speed, attenuation. Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units as above.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('eyring_mean_coefficient', volume, surface_area, reverberation_time, speed, attenuation);
end
