function [result, err, state] = sos_filter(sos, state, input, varargin)
% SOS filter; `sos_len` and `state_len` count rows of six and two scalars; writes `input_len` output slots and updates state.
% Usage: result = ricemath.acoustics.sos_filter(sos, state, input)
% Input sos: real matrix.
% Input state: real matrix.
% Input input: real vector.
% Real vectors (may be empty); optional final scalar selects output buffer capacity.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'sos_filter', sos, state, input, varargin{:});
end
