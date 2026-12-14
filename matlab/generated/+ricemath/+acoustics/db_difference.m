function [result, err, state] = db_difference(total, background, varargin)
% The energy difference of levels, in dB.
% Usage: result = ricemath.acoustics.db_difference(total, background)
% Input total: dB.
% Input background: dB.
% Singleton expansion; optional empty single selects f32 without rounding integer inputs.
% Outputs: numeric array; units described in the first help line.
% [result, err, state]: C error struct (or []), updated SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'db_difference', total, background, varargin{:});
end
