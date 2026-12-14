function [result, err, state] = ricemath_acoustics_call(outputs, name, varargin)
    % Call C once; the public wrapper's output count selects its error form.
    % Copyright (c) 2026 Kevin J. Rice

    [result, err, state] = ricemath_acoustics_mex(name, varargin{:});
    if isempty(err)
        return;
    end
    if strcmp(err.kind_name, 'invalid_input')
        err.message = ['invalid input ', err.field, ': ', err.reason];
    elseif strcmp(err.kind_name, 'no_value')
        err.message = ['no value: ', err.reason];
    else
        err.message = [err.kind_name, ': ', err.reason];
    end
    if outputs < 2
        error(['ricemath:acoustics:', err.kind_name], '%s', err.message);
    end
end
