function result = power_ratio_from_db(level)
% Power ratio from a level in dB, dimensionless.
% Usage: result = ricemath.acoustics.power_ratio_from_db(level)
% Input level: dB.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('power_ratio_from_db', level);
end
