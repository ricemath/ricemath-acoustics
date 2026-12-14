function result = sabine_absorption_area(volume, reverberation_time, speed, attenuation)
% Sabine absorption area in square metres.
% Usage: result = ricemath.acoustics.sabine_absorption_area(volume, reverberation_time, speed, attenuation)
% Inputs: volume, reverberation_time, speed, attenuation. Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units as above.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('sabine_absorption_area', volume, reverberation_time, speed, attenuation);
end
