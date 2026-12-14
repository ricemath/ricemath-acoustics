function [result, err, state] = schroeder_decay(impulse, varargin)
% Decay curve in dB; writes `impulse_len` slots and preserves later slots.
% Usage: result = ricemath.acoustics.schroeder_decay(impulse)
% Input impulse: real vector.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'schroeder_decay', impulse, varargin{:});
end
