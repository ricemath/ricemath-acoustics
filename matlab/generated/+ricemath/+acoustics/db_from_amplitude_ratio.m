function result = db_from_amplitude_ratio(ratio)
% Amplitude-ratio level, in dB.
% Usage: result = ricemath.acoustics.db_from_amplitude_ratio(ratio)
% Input ratio: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('db_from_amplitude_ratio', ratio);
end
