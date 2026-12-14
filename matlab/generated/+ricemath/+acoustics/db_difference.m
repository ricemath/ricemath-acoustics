function [result, err, state] = db_difference(total, background, varargin)
% The energy difference of levels, in dB.
% Usage: result = ricemath.acoustics.db_difference(total, background)
% Input total: dB.
% Input background: dB.
% Real arrays, with singleton expansion.
% Outputs: numeric array; units described in the first help line.
% Errors: ricemath:acoustics:<C error kind>; message contains C detail.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'db_difference', total, background, varargin{:});
end
