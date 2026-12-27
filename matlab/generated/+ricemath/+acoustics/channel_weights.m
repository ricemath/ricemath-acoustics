function [result, err, state] = channel_weights(layout, varargin)
% Channel weights of a layout; out receives the written count.
% Usage: result = ricemath.acoustics.channel_weights(layout)
% Input layout: dimensionless.
% Output: one weight for each channel of the layout.
% Optional final scalar is not used here.
% Outputs: real column vector, matrix or scalar; units described in the first help line.
% [result, err, state]: C error struct (or []), SOS state; one output throws.
% Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_call(nargout, 'channel_weights', layout, varargin{:});
end
