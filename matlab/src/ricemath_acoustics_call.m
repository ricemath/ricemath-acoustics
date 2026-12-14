function result = ricemath_acoustics_call(name, varargin)
    % Call the acoustics C library through the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_acoustics_mex(name, varargin{:});
end
