function test_uncertain()
    % Measured scalar structs: reference gradients, plain bits, errors, warnings and independence.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows()
%!    lines = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), '\n');
%!    rows = {};
%!    for k = 1:numel(lines)
%!        if lines{k}(1) == '#'
%!            continue
%!        end
%!        parts = strsplit(lines{k}, "\t");
%!        rows(end + 1, :) = {parts{1}, str2double(strsplit(parts{2}, ',')), ...
%!                            str2double(strsplit(parts{3}, ','))};
%!    end
%!endfunction

%!function out = measured(values, devs)
%!    out = cell(1, numel(values));
%!    for k = 1:numel(values)
%!        out{k} = struct('value', values(k), 'std_dev', devs(k));
%!    end
%!endfunction

%!test
%! % Plain numbers keep the plain result type and bits; exact structs add nothing.
%! rows = reference_rows();
%! warning('off', 'all');
%! for k = 1:size(rows, 1)
%!     [name, x, g] = rows{k, :};
%!     args = num2cell(x); plain = ricemath.acoustics.(name)(args{:});
%!     assert(isa(plain, 'double'));
%!     r = ricemath_acoustics_mex(name, measured(x, zeros(size(x))){:});
%!     assert(typecast(r.value, 'uint64'), typecast(plain, 'uint64'));
%!     assert(r.std_dev, 0);
%!     assert(numel(r.gradient), numel(g));
%!     assert(r.gradient, g, -1e-9);
%! end
%! r = ricemath_acoustics_mex('wavelength', 343, struct('value', 1000, 'std_dev', 0));
%! assert(r.value, ricemath.acoustics.wavelength(343, 1000));
%!test
%! % Variance is the sum of squared gradient-weighted deviations; the gradient gives correlation.
%! rows = reference_rows();
%! warning('off', 'all');
%! for k = 1:size(rows, 1)
%!     [name, x, g] = rows{k, :};
%!     devs = 1e-4 * abs(x) + 1e-6;
%!     r = ricemath_acoustics_mex(name, measured(x, devs){:});
%!     assert(r.std_dev, sqrt(sum((g .* devs) .^ 2)), -1e-8);
%!     full = sqrt(devs * (r.gradient' * r.gradient) * devs');
%!     assert(isfinite(full));
%! end
%!test
%! % A zero deviation contributes nothing.
%! a = ricemath_acoustics_mex('air_density', struct('value', 293.15, 'std_dev', 0), ...
%!                            struct('value', 101325, 'std_dev', 100));
%! b = ricemath_acoustics_mex('air_density', 293.15, struct('value', 101325, 'std_dev', 100));
%! assert(a.std_dev, b.std_dev);
%! assert(a.std_dev > 0);
%!test
%! % Errors: struct array, bad std_dev, missing field, core error, wrong class.
%! s = struct('value', 293.15, 'std_dev', 1);
%! try, ricemath_acoustics_mex('speed_of_sound_air', [s, s]); assert(false);
%! catch err, assert(~isempty(strfind(err.message, 'struct array'))); end
%! try, ricemath.acoustics.speed_of_sound_air(struct('value', 293.15, 'std_dev', -1)); assert(false);
%! catch err, assert(~isempty(strfind(err.message, 'std_dev'))); end
%! try, ricemath.acoustics.speed_of_sound_air(struct('value', 293.15, 'std_dev', NaN)); assert(false);
%! catch err, assert(~isempty(strfind(err.message, 'std_dev'))); end
%! try, ricemath.acoustics.speed_of_sound_air(struct('value', 293.15, 'std_dev', Inf)); assert(false);
%! catch err, assert(~isempty(strfind(err.message, 'std_dev'))); end
%! try, ricemath.acoustics.speed_of_sound_air(struct('value', 293.15)); assert(false);
%! catch err, assert(~isempty(strfind(err.message, 'std_dev'))); end
%! try, ricemath.acoustics.speed_of_sound_air(struct('value', -5, 'std_dev', 1)); assert(false);
%! catch err, assert(~isempty(err.message)); end
%! try, ricemath.acoustics.speed_of_sound_air('x'); assert(false);
%! catch err, assert(~isempty(err.message)); end
%!test
%! % Near an input limit the full result comes back with the near_limit warning.
%! lastwarn('');
%! r = ricemath.acoustics.speed_of_sound_air(struct('value', 1.5, 'std_dev', 1));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:acoustics:near_limit');
%! assert(isfinite(r.value) && isfinite(r.std_dev));
%!test
%! % The plain path is unchanged and returns a double.
%! v = ricemath.acoustics.speed_of_sound_air(293.15);
%! assert(isa(v, 'double') && isscalar(v));
