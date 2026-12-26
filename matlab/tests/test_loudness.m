function value = test_loudness(name, a)
    % Call one loudness or recording function with the arguments of a reference row.
    % Copyright (c) 2026 Kevin J. Rice
    f = str2func(['ricemath.acoustics.', name]);
    switch name
        case 'segment_length'
            value = f(a(1));
        case 'k_weighting_design'
            out = f(a(1));
            value = out(a(2) * 6 + a(3) + 1);
        case 'loudness_from_power'
            value = f(a(1));
        case 'loudness_from_power_u'
            value = f(a(1), a(2));
        case 'windowed_loudness'
            out = f(a(3:end)', a(1));
            value = out(a(2) + 1);
        case {'momentary_loudness_series', 'short_term_loudness_series'}
            out = f(a(2:end)');
            value = out(a(1) + 1);
        case 'integrated_loudness'
            value = f(a');
        case 'highest_band_index'
            value = f(a(1), a(2));
        case 'calibration_factor'
            value = f(a(2:end)', a(1));
        case 'calibration_level_u'
            value = f(a(1), a(2));
        case 'band_bank_levels'
            out = f(a(1), a(2), a(3));
            value = out(1);
        otherwise
            value = NaN;
    end
end

%!function check_file(path)
%!    lines = strsplit(fileread(path), "\n");
%!    seen = 0;
%!    for index = 1:numel(lines)
%!        row = lines{index};
%!        if isempty(row) || row(1) == '#' || strncmp(row, 'function', 8)
%!            continue
%!        end
%!        parts = strsplit(row, "\t");
%!        a = str2double(strsplit(parts{2}, ';'));
%!        want = str2double(parts{3});
%!        got = test_loudness(parts{1}, a);
%!        if ~isnan(got)
%!            seen = seen + 1;
%!            assert(abs(got - want) <= 1e-9 * max(1, abs(want)), [parts{1}, ': ', parts{2}]);
%!        end
%!    end
%!    assert(seen > 0);
%!endfunction
%!test
%! check_file('tests/data/loudness.tsv');
%!test
%! check_file('tests/data/recording.tsv');
%!test
%! single_result = ricemath.acoustics.loudness_from_power(single(0.5));
%! assert(isa(single_result, 'single'));
%! assert(double(single_result), ricemath.acoustics.loudness_from_power(0.5), 1e-3);
%!error <invalid> ricemath.acoustics.loudness_from_power(-1)
%!error <invalid> ricemath.acoustics.segment_length(-8000)
%!error <invalid> ricemath.acoustics.k_weighting_design(0)
%!error <invalid> ricemath.acoustics.highest_band_index(1, -1)
%!error <invalid> ricemath.acoustics.calibration_factor([1; 2], -1)
%!error <invalid> ricemath.acoustics.calibration_level_u(-1, 0.1)
%!error <invalid> ricemath.acoustics.loudness_from_power_u(1, -1)
%!error <invalid> ricemath.acoustics.integrated_loudness([-1; 1])
%!error <invalid> ricemath.acoustics.momentary_loudness_series([-1; 1])
%!error <invalid> ricemath.acoustics.short_term_loudness_series([-1; 1])
%!error <invalid> ricemath.acoustics.windowed_loudness([1; 2], 0)
%!error <invalid> ricemath.acoustics.band_bank_levels(1, 0, 1)
