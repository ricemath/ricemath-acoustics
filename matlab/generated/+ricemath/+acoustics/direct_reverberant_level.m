function result = direct_reverberant_level(power_level, directivity, distance, room_constant)
% Direct and reverberant sound level in dB.
% Usage: result = ricemath.acoustics.direct_reverberant_level(power_level, directivity, distance, room_constant)
% Input power_level: dB.
% Input directivity: dimensionless.
% Input distance: m.
% Input room_constant: m^2.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('direct_reverberant_level', power_level, directivity, distance, room_constant);
end
