function [result, err, state] = peak_level(pressures, reference, varargin)
% Peak pressure level in dB.
% Usage: result = ricemath.acoustics.peak_level(pressures, reference)
% Input pressures: real vector.
% Input reference: dimensionless scalar.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'peak_level', pressures, reference, varargin{:});
end
