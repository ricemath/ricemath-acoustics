function result = frequency_weighting(weighting, frequency)
% Selected frequency weighting in dB.
% Usage: result = ricemath.acoustics.frequency_weighting(weighting, frequency)
% Input weighting: dimensionless.
% Input frequency: Hz.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('frequency_weighting', weighting, frequency);
end
