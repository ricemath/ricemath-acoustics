function result = room_constant(absorption_area, mean_coefficient)
% Room constant in square metres.
% Usage: result = ricemath.acoustics.room_constant(absorption_area, mean_coefficient)
% Input absorption_area: m^2.
% Input mean_coefficient: dimensionless.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('room_constant', absorption_area, mean_coefficient);
end
