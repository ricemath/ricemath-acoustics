function [result, err, state] = eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation, varargin)
% Eyring reverberation time in seconds for SI inputs.
% Usage: result = ricemath.acoustics.eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)
% Input volume: m^3.
% Input surface_area: m^2.
% Input mean_coefficient: dimensionless.
% Input speed: m/s.
% Input attenuation: 1/m.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'eyring_reverberation_time', volume, surface_area, mean_coefficient, speed, attenuation, varargin{:});
end
