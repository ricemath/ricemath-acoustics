function [result, err, state] = dose_to_twa(dose, criterion_level, exchange_rate, varargin)
% Dose to twa.
% Usage: result = ricemath.acoustics.dose_to_twa(dose, criterion_level, exchange_rate)
% Input dose: dimensionless.
% Input criterion_level: dB.
% Input exchange_rate: dB.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'dose_to_twa', dose, criterion_level, exchange_rate, varargin{:});
end
