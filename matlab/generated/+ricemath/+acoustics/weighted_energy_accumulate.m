function [result, err, state] = weighted_energy_accumulate(sos, state, samples, calibration, energy, varargin)
% Add the weighted energy of a part of a recording; rows as in the SOS filter.
% Usage: result = ricemath.acoustics.weighted_energy_accumulate(sos, state, samples, calibration, energy)
% Input sos: real matrix.
% Input state: real matrix.
% Input samples: real matrix.
% Input calibration: dimensionless.
% Input energy: dimensionless.
% sos may be empty; use [energy, err, state] to continue.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'weighted_energy_accumulate', sos, state, samples, calibration, energy, varargin{:});
end
