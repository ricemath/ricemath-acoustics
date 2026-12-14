function result = mean_free_path(volume, area)
% Mean free path; SI units.
% Usage: result = ricemath.acoustics.mean_free_path(volume, area)
% Input volume: m^3.
% Input area: m^2.
% Real arrays, with singleton expansion.
% Units: SI (K, Pa, m, kg, s), Hz, radians, dB; ratios dimensionless.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('mean_free_path', volume, area);
end
