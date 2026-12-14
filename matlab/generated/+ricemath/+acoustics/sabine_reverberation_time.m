function [result, err, state] = sabine_reverberation_time(volume, absorption_area, speed, attenuation, varargin)
% Sabine reverberation time in seconds for SI inputs.
% Usage: result = ricemath.acoustics.sabine_reverberation_time(volume, absorption_area, speed, attenuation)
% Input volume: m^3.
% Input absorption_area: m^2.
% Input speed: m/s.
% Input attenuation: 1/m.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'sabine_reverberation_time', volume, absorption_area, speed, attenuation, varargin{:});
end
