function [result, err, state] = band_bank_accumulate(order, sos, state, samples, calibration, energy, varargin)
% Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.
% Usage: result = ricemath.acoustics.band_bank_accumulate(order, sos, state, samples, calibration, energy)
% Input order: dimensionless.
% Input sos: real matrix.
% Input state: real matrix.
% Input samples: real matrix.
% Input calibration: dimensionless.
% Input energy: dimensionless.
% Use [energy, err, state]; state is one row of two scalars per SOS row.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_bank_accumulate', order, sos, state, samples, calibration, energy, varargin{:});
end
