function value = test_loudness(name, fields)
    % Call one loudness or recording function with the arguments of a reference row.
    % Copyright (c) 2026 Kevin J. Rice
    a = str2double(fields);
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
            value = recording_row(name, a, fields);
    end
end

function value = recording_row(name, a, fields)
    % Call one recording or programme function with the arguments of a reference row.
    f = str2func(['ricemath.acoustics.', name]);
    switch name
        case 'band_bank_design'
            out = f(a(1), a(2), a(3), a(4), 1);
            value = out(a(5) + 1, a(6) + 1);
        case 'band_bank_accumulate'
            sos = ricemath.acoustics.band_bank_design(a(1), a(2), a(3), a(4), 1);
            out = f(a(3), sos, [], a(7:end)', a(5), 0);
            value = out(1);
        case 'recording_band_levels'
            out = f(a(1), a(2), a(3), a(7:end)', a(4), a(5), a(6), 1);
            value = out(1);
        case 'weighted_energy_accumulate'
            value = f([], [], a(2:end)', a(1), 0);
        case 'recording_total_level'
            value = f(2, a(4:end)', a(1), a(2), a(3));
        case 'recording_level_series'
            out = f(2, a(5:end)', a(1), a(2), a(4), a(3));
            value = out(end);
        case 'channel_weights'
            out = f(a(1));
            value = out(a(2) + 1);
        case 'segment_powers'
            [samples, weights] = synthetic(a, fields);
            out = f(samples, weights, a(1), []);
            value = out(a(6) + 1);
        case 'programme_loudness'
            samples = synthetic(a, fields);
            value = f(a(2), samples, a(1));
        otherwise
            error('test_loudness:unknown', 'unknown function name %s', name);
    end
end

function [samples, weights] = synthetic(a, fields)
    % Planar test signal of the generator: fs;layout;freq;amps;gains.
    weights = ricemath.acoustics.channel_weights(a(2));
    amps = str2double(strsplit(fields{4}, ':'));
    gains = str2double(strsplit(fields{5}, ':'));
    segment = ricemath.acoustics.segment_length(a(1));
    index = (0:segment * numel(gains) - 1)';
    samples = zeros(numel(index), numel(weights));
    gain = gains(floor(index / segment) + 1)';
    for c = 1:numel(weights)
        samples(:, c) = amps(c) * gain .* sin(2 * pi * (a(3) + 137 * (c - 1)) * index / a(1));
    end
end

%!function seen = check_file(path)
%!    lines = strsplit(fileread(path), "\n");
%!    seen = 0;
%!    rows = 0;
%!    for index = 1:numel(lines)
%!        row = lines{index};
%!        if isempty(row) || row(1) == '#' || strncmp(row, 'function', 8)
%!            continue
%!        end
%!        rows = rows + 1;
%!        parts = strsplit(row, "\t");
%!        want = str2double(parts{3});
%!        got = test_loudness(parts{1}, strsplit(parts{2}, ';'));
%!        assert(abs(got - want) <= 1e-9 * max(1, abs(want)), [parts{1}, ': ', parts{2}]);
%!        seen = seen + 1;
%!    end
%!    assert(seen > 0);
%!    assert(seen, rows);
%!endfunction
%!function kind = fault_kind(varargin)
%!    kind = 'none';
%!    try
%!        feval(varargin{:});
%!    catch fault
%!        kind = fault.identifier;
%!    end
%!endfunction
%!function tone = tone_of(count)
%!    tone = 0.5 * sin(2 * pi * 997 * (0:count - 1)' / 48000) + 0.1;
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
%!error <unknown function name> test_loudness('no_such_function', {'1'})
%!test
%! k = 'ricemath:acoustics:invalid_input';
%! assert(fault_kind('ricemath.acoustics.band_bank_design', 1, 0, 2, -1, 1), k);
%! assert(fault_kind('ricemath.acoustics.band_bank_accumulate', 2, ones(3, 6), [], ...
%!                    [1; 2], 1, 0), k);
%! assert(fault_kind('ricemath.acoustics.recording_band_levels', 1, 0, 2, [1; 2; 3], ...
%!                    -1, 1, 1, 1), k);
%! assert(fault_kind('ricemath.acoustics.weighted_energy_accumulate', [], [], [1 2; 3 4], 1, 0), k);
%! assert(fault_kind('ricemath.acoustics.recording_total_level', 99, [1; 2], 8000, 1, 1), k);
%! assert(fault_kind('ricemath.acoustics.recording_level_series', 2, [1; 2], 8000, 1, 1, -1), k);
%! assert(fault_kind('ricemath.acoustics.channel_weights', 99), k);
%! assert(fault_kind('ricemath.acoustics.segment_powers', ones(10, 2), 1, 48000, []), k);
%! assert(fault_kind('ricemath.acoustics.programme_loudness', 0, ones(10, 2), 48000), k);
%!test
%! % Samples with the wrong column count give invalid_input and Octave goes on.
%! try
%!     ricemath.acoustics.programme_loudness(0, ones(4800, 3), 48000);
%!     error('test:no_error', 'expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:acoustics:invalid_input');
%! end
%! assert(ricemath.acoustics.channel_weights(0), 1);
%!test
%! % A single call gives the double result within the tolerance of the test.
%! x = tone_of(9600); xs = single(x); tol = 1e-3;
%! d = ricemath.acoustics.band_bank_design(1, 0, 2, 48000, 2);
%! s = ricemath.acoustics.band_bank_design(1, 0, 2, single(48000), 2);
%! assert(double(s), d, 1e-4);
%! e1 = ricemath.acoustics.band_bank_accumulate(2, d, [], x, 1, [0; 0]);
%! e2 = ricemath.acoustics.band_bank_accumulate(2, d, [], xs, 1, [0; 0]);
%! assert(double(e2), e1, tol * max(1, max(abs(e1))));
%! l1 = ricemath.acoustics.recording_band_levels(1, 0, 2, x, 48000, 1, 1, 2);
%! l2 = ricemath.acoustics.recording_band_levels(1, 0, 2, xs, 48000, 1, 1, 2);
%! assert(double(l2), l1, tol * 100);
%! w1 = ricemath.acoustics.weighted_energy_accumulate(d, [], x, 1, 0);
%! w2 = ricemath.acoustics.weighted_energy_accumulate(d, [], xs, 1, 0);
%! assert(double(w2), w1, tol * max(1, abs(w1)));
%! t1 = ricemath.acoustics.recording_total_level(2, x, 48000, 1, 1);
%! t2 = ricemath.acoustics.recording_total_level(2, xs, 48000, 1, 1);
%! assert(double(t2), t1, tol * 100);
%! v1 = ricemath.acoustics.recording_level_series(2, x, 48000, 1, 1, 0.125);
%! v2 = ricemath.acoustics.recording_level_series(2, xs, 48000, 1, 1, 0.125);
%! assert(double(v2(end)), v1(end), tol * 100);
%! c1 = ricemath.acoustics.channel_weights(2);
%! c2 = ricemath.acoustics.channel_weights(single(2));
%! assert(double(c2), c1, tol);
%! seg = ricemath.acoustics.segment_length(48000);
%! y = [tone_of(seg * 4), 0.5 * tone_of(seg * 4)]; ys = single(y);
%! p1 = ricemath.acoustics.segment_powers(y, [1; 1], 48000, []);
%! p2 = ricemath.acoustics.segment_powers(ys, [1; 1], 48000, []);
%! assert(double(p2), p1, tol * max(1, max(abs(p1))));
%! g1 = ricemath.acoustics.programme_loudness(1, y, 48000);
%! g2 = ricemath.acoustics.programme_loudness(1, ys, 48000);
%! assert(double(g2), g1, tol * 100);
%!test
%! % Two parts with the state of the first part give the result of one call.
%! seg = ricemath.acoustics.segment_length(48000);
%! y = [tone_of(seg * 6), 0.5 * tone_of(seg * 6)];
%! whole = ricemath.acoustics.segment_powers(y, [1; 1], 48000, []);
%! [first, err, state] = ricemath.acoustics.segment_powers(y(1:3 * seg, :), [1; 1], 48000, []);
%! assert(isempty(err));
%! second = ricemath.acoustics.segment_powers(y(3 * seg + 1:end, :), [1; 1], 48000, state);
%! assert([first; second], whole, 1e-12 * max(1, max(abs(whole))));
%! x = tone_of(9600);
%! d = ricemath.acoustics.band_bank_design(1, 0, 2, 48000, 2);
%! one = ricemath.acoustics.band_bank_accumulate(2, d, [], x, 1, [0; 0]);
%! [part, err, state] = ricemath.acoustics.band_bank_accumulate(2, d, [], x(1:4000), 1, [0; 0]);
%! assert(isempty(err));
%! two = ricemath.acoustics.band_bank_accumulate(2, d, state, x(4001:end), 1, part);
%! assert(two, one, 1e-12 * max(1, max(abs(one))));
%! one = ricemath.acoustics.weighted_energy_accumulate(d, [], x, 1, 0);
%! [part, err, state] = ricemath.acoustics.weighted_energy_accumulate(d, [], x(1:4000), 1, 0);
%! assert(isempty(err));
%! two = ricemath.acoustics.weighted_energy_accumulate(d, state, x(4001:end), 1, part);
%! assert(two, one, 1e-12 * max(1, abs(one)));
