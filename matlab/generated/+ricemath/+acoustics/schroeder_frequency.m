function [result, err, state] = schroeder_frequency(reverberation_time, volume, speed, varargin)
% Schroeder frequency in Hz.
% Usage: result = ricemath.acoustics.schroeder_frequency(reverberation_time, volume, speed)
% Input reverberation_time: s.
% Input volume: m^3.
% Input speed: m/s.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'schroeder_frequency', reverberation_time, volume, speed, varargin{:});
end
