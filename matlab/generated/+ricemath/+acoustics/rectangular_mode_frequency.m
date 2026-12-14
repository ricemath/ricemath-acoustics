function result = rectangular_mode_frequency(lengths, orders, speed)
% Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.
% Usage: result = ricemath.acoustics.rectangular_mode_frequency(lengths, orders, speed)
% Input lengths: real vector.
% Input orders: real vector.
% Input speed: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('rectangular_mode_frequency', lengths, orders, speed);
end
