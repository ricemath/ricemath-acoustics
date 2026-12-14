function result = dose_to_twa(dose, criterion_level, exchange_rate)
% Dose to twa.
% Usage: result = ricemath.acoustics.dose_to_twa(dose, criterion_level, exchange_rate)
% Input dose: dimensionless.
% Input criterion_level: dB.
% Input exchange_rate: dB.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('dose_to_twa', dose, criterion_level, exchange_rate);
end
