function [result, err, state] = sos_filter(sos, state, input, varargin)
% SOS filter; `sos_len` and `state_len` count rows of six and two scalars; writes `input_len` output slots and updates state.
% Usage: result = ricemath.acoustics.sos_filter(sos, state, input)
% Input sos: real matrix.
% Input state: real matrix.
% Input input: real vector.
% Real vectors; an empty vector is allowed where the C library allows it.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'sos_filter', sos, state, input, varargin{:});
end
