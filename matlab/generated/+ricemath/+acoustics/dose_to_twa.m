function [result, err, state] = dose_to_twa(dose, criterion_level, exchange_rate, varargin)
% Dose to twa.
% Usage: result = ricemath.acoustics.dose_to_twa(dose, criterion_level, exchange_rate)
% Input dose: dimensionless.
% Input criterion_level: dB.
% Input exchange_rate: dB.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'dose_to_twa', dose, criterion_level, exchange_rate, varargin{:});
end
