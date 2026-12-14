function result = modal_density(volume, area, edge_length, frequency, speed)
% Modal density; SI units.
% Usage: result = ricemath.acoustics.modal_density(volume, area, edge_length, frequency, speed)
% Input volume: m^3.
% Input area: m^2.
% Input edge_length: m.
% Input frequency: Hz.
% Input speed: m/s.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('modal_density', volume, area, edge_length, frequency, speed);
end
