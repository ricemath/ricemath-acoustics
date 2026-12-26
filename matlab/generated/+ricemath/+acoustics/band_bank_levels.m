function [result, err, state] = band_bank_levels(energy, count, reference, varargin)
% Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.
% Usage: result = ricemath.acoustics.band_bank_levels(energy, count, reference)
% Input energy: real vector.
% Input count: dimensionless scalar.
% Input reference: dimensionless scalar.
% Real vectors (may be empty); optional final scalar selects buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'band_bank_levels', energy, count, reference, varargin{:});
end
