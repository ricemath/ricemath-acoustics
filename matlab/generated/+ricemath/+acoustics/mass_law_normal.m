function result = mass_law_normal(surface_mass, frequency, impedance)
% Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.
% Usage: result = ricemath.acoustics.mass_law_normal(surface_mass, frequency, impedance)
% Input surface_mass: kg/m^2.
% Input frequency: Hz.
% Input impedance: rayl.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call('mass_law_normal', surface_mass, frequency, impedance);
end
