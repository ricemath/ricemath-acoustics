function result = critical_distance(directivity, room_constant)
% Critical distance in metres.
% Usage: result = ricemath.acoustics.critical_distance(directivity, room_constant)
% Input directivity: dimensionless.
% Input room_constant: m^2.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('critical_distance', directivity, room_constant);
end
