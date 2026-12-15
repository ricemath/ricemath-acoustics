function result = version()
% Return the C library version string.
% Usage: result = ricemath.acoustics.version()
% Inputs: none. Outputs: version text.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_call(1, 'version');
end
