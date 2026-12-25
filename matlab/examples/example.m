% Example calls of the ricemath acoustics functions for Octave and MATLAB.
% Copyright (c) 2026 Kevin J. Rice

lambda = ricemath.acoustics.wavelength(343, 1000);
fprintf('wavelength %.12g\n', lambda);
total = ricemath.acoustics.db_sum([60, 60]);
fprintf('db_sum %.12g\n', total);
speed = ricemath.acoustics.speed_of_sound_air(293.15);
fprintf('speed_of_sound_air %.12g\n', speed);
length = ricemath.acoustics.wavelength(343, 500);
fprintf('wavelength %.12g\n', length);
rt = ricemath.acoustics.sabine_reverberation_time(200, 100, 343, 0);
fprintf('sabine_reverberation_time %.12g\n', rt);
[value, err] = ricemath.acoustics.db_from_power_ratio(-1);
fprintf('empty %d status %d %s\n', isempty(value), err.status, err.message);
