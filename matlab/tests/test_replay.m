function test_replay()
    % Replay native Rust R records through every public MATLAB wrapper.
    % Copyright (c) 2026 Kevin J. Rice

    path = getenv('RICEMATH_ACOUSTICS_RESULTS');
    assert(~isempty(path), 'RICEMATH_ACOUSTICS_RESULTS must name the native results');
    source = fileread('wasm/src/lib.rs');
    table = regexp(source, 'pub const FUNCTION_NAMES[^=]*= \[([^;]+)\];', 'tokens', 'once');
    names = regexp(table{1}, 'c"([^"]+)"', 'tokens');
    names = cellfun(@(item) item{1}, names, 'UniformOutput', false);
    bound = ricemath_acoustics_call(1, 'functions');
    assert(sort(names(:)), sort(bound(:)));
    lines = strsplit(fileread(path), '\n');
    closed = strsplit(strtrim(fileread('docs/withdrawn.txt')), '\n');
    closed = cellfun(@(row) strtok(row, sprintf('\t')), closed, 'UniformOutput', false);
    seen = false(2, numel(names));
    seen(:, ismember(names, closed)) = true;
    % These two have no replay rows; the test below checks them directly.
    seen(:, ismember(names, {'sos_response_db', 'sos_filter'})) = true;
    count = 0;
    differences = 0;
    expected_count = -1;
    started = tic();
    for line = 1:numel(lines)
        if strncmp(lines{line}, 'END ', 4)
            expected_count = str2double(lines{line}(5:end));
        elseif strncmp(lines{line}, sprintf('R\t'), 2)
            fields = strsplit(lines{line}, '\t', 'collapsedelimiters', false);
            id = str2double(fields{3}) + 1;
            narrow = strcmp(fields{2}, 'f32');
            seen(1 + narrow, id) = true;
            count = count + 1;
            try
                if any(strcmp(names{id}, closed))
                    same = true;
                else
                    same = replay_row(fields, names{id}, narrow);
                end
            catch fault
                same = false;
                if differences < 10
                    fprintf('line %d %s: %s\n', line, names{id}, fault.message);
                end
            end
            if ~same
                differences = differences + 1;
                if differences <= 10
                    fprintf('difference: line %d %s (%s)\n', line, names{id}, fields{4});
                end
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d differences, %.3f seconds\n', ...
            count, differences, toc(started));
    assert(count, expected_count, 'R count differs from END');
    assert(all(seen(:)), 'every bound function needs both precisions');
    assert(differences, 0);
end

function same = replay_row(fields, name, narrow)
    args = decode(fields{5});
    inputs = arguments_for(name, args);
    inputs = precision_and_buffers(inputs, fields, name, narrow);
    [result, err, state] = feval(['ricemath.acoustics.', name], inputs{:});
    status = 0;
    detail = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            detail = err.field;
        end
    end
    if isstruct(result)
        result = [result.lower, result.centre, result.upper];
    elseif strcmp(name, 'sos_filter')
        result = [result(:); reshape(state.', [], 1)];
    elseif size(result, 2) == 6
        result = reshape(result.', [], 1);
    end
    actual = typecast(double(result(:)), 'uint64');
    expected_values = decode(fields{6});
    expected = typecast(expected_values(:), 'uint64');
    same = status == str2double(fields{7}) && strcmp(detail, fields{8}) && ...
            isequal(actual(:), expected(:));
end

function inputs = precision_and_buffers(inputs, fields, name, narrow)
    if narrow
        % Integer arguments retain their exact C value, even with single real inputs.
        integers = integer_positions(name);
        for index = 1:numel(inputs)
            if ~ismember(index, integers)
                inputs{index} = single(inputs{index});
            end
        end
    end
    if narrow && ismember(name, {'exact_centre_frequency', 'band_edges'})
        inputs{end + 1} = single([]);
    end
    if numel(fields) > 8 && ~isempty(fields{9})
        capacities = str2double(strsplit(fields{9}, ','));
        if strcmp(name, 'sos_filter')
            inputs{2} = inputs{2}(1:min(end, capacities(2)), :);
        end
        inputs{end + 1} = capacities(1);
    end
end

function values = decode(text)
    if strcmp(text, '-')
        values = [];
        return
    end
    words = reshape([text, ','], 17, []).';
    words = words(:, 1:16);
    values = hex2num(words).';
end

function inputs = arguments_for(name, args)
    inputs = num2cell(args);
    switch name
        case {'db_sum', 'db_mean', 'schroeder_decay'}
            inputs = {args};
        case {'equivalent_level', 'exceedance_level', 'peak_level', 'centre_time'}
            inputs = {args(2:end), args(1)};
        case {'exposure_level', 'decay_time', 'clarity', 'definition', ...
              'exponential_mean_squares'}
            inputs = {args(3:end), args(1), args(2)};
        case {'decay_time_between', 'max_time_weighted_level'}
            inputs = {args(4:end), args(1), args(2), args(3)};
        case {'absorption_area', 'mean_absorption_coefficient'}
            count = args(1);
            inputs = {args(2:1 + count), args(2 + count:end)};
        case 'millington_reverberation_time'
            count = args(4);
            inputs = {args(1), args(5:4 + count), args(5 + count:end), args(2), args(3)};
        case 'daily_exposure_level'
            count = args(2);
            inputs = {args(3:2 + count), args(3 + count:end), args(1)};
        case 'noise_dose'
            count = args(5);
            inputs = [{args(6:5 + count), args(6 + count:end)}, num2cell(args(1:4))];
        case 'rectangular_mode_frequency'
            inputs = {args(2:4), args(5:7), args(1)};
        case 'fitzroy_reverberation_time'
            inputs = {args(1), args(3:5), args(6:8), args(2)};
        case 'sos_response_db'
            inputs = {reshape(args(3:end), 6, []).', args(1), args(2)};
        case 'sos_filter'
            count = args(1);
            inputs = {reshape(args(2:1 + 6 * count), 6, []).', ...
                      reshape(args(2 + 6 * count:1 + 8 * count), 2, []).', ...
                      args(2 + 8 * count:end)};
        case {'weighted_band_levels', 'weighted_total_level'}
            inputs = [num2cell(args(1:3)), {args(4:end)}];
    end
end

function positions = integer_positions(name)
    positions = [];
    switch name
        case {'exact_centre_frequency', 'band_edges'}
            positions = [1, 2];
        case {'band_index', 'frequency_weighting', 'weighting_filter'}
            positions = 1;
        case 'band_filter'
            positions = [1, 2, 3];
        case 'decay_time'
            positions = 3;
        case 'rectangular_mode_frequency'
            positions = 2;
        case {'weighted_band_levels', 'weighted_total_level'}
            positions = [1, 2, 3];
    end
end

%!test
%! saved = getenv('RICEMATH_ACOUSTICS_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_ACOUSTICS_RESULTS', '');
%!     try
%!         test_replay(); error('test:no_error', 'expected missing results');
%!     catch fault
%!         assert(~isempty(strfind(fault.message, 'RICEMATH_ACOUSTICS_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_ACOUSTICS_RESULTS', saved);
%! end_unwind_protect
%!test
%! test_replay();
%!test
%! gains = {[1, 0, 0, 1, 0, 0], 0; [10, 0, 0, 1, 0, 0], 20};
%! for k = 1:2
%!     value = ricemath.acoustics.sos_response_db(gains{k, 1}, 1000, 48000);
%!     assert(value, gains{k, 2}, 1e-9);
%!     value = ricemath.acoustics.sos_response_db(single(gains{k, 1}), single(1000), single(48000));
%!     assert(double(value), gains{k, 2}, 1e-5);
%! end
