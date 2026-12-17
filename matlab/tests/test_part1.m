function value = test_part1(text)
    % Decode exact Rust f64 hexadecimal bits for the gateway tests.
    % Copyright (c) 2026 Kevin J. Rice
    bits = bitor(bitshift(uint64(hex2dec(text(1:8))), 32), uint64(hex2dec(text(9:16))));
    value = typecast(bits, 'double');
end

%!test
%! version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.acoustics.version(), version{1});
%!test
%! names = ricemath_acoustics_mex('functions');
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+acoustics', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end
%! [found, ~] = system('python3 -c "" 2>&1');
%! if found ~= 0
%!     disp('SKIP: python3 is not installed');
%!     return;
%! end
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listing), '\n')), sort(names'));
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(~any(ismember(strsplit(strtrim(skipped), '\n'), names)));
%!test
%! values = ricemath.acoustics.wavelength([300; 320], [100, 200, 400]);
%! assert(size(values), [2, 3]);
%! assert(values, [3, 1.5, 0.75; 3.2, 1.6, 0.8]);
%! assert(isa(ricemath.acoustics.wavelength(single(300), 100), 'single'));
%!test
%! try
%!     ricemath.acoustics.speed_of_sound_air(-1);
%!     error('test:no_error', 'expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:acoustics:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'temperature')));
%! end
%!test
%! % Expected bits come from one native Rust fixture_results run in the gate.
%! lines = strsplit(fileread(getenv('RICEMATH_ACOUSTICS_RESULTS')), '\n');
%! names = {'db_from_power_ratio', 'speed_of_sound_air', 'a_weighting'};
%! ids = [0, 7, 17];
%! seen = zeros(2, 3);
%! for index = 1:numel(lines)
%!     fields = strsplit(lines{index}, '\t', 'collapsedelimiters', false);
%!     if numel(fields) < 8 || ~strcmp(fields{1}, 'R') || ~strcmp(fields{7}, '0')
%!         continue;
%!     end
%!     column = find(ids == str2double(fields{3}));
%!     if isempty(column); continue; end
%!     input = test_part1(fields{5}); expected = test_part1(fields{6});
%!     narrow = strcmp(fields{2}, 'f32');
%!     if narrow; input = single(input); expected = single(expected); end
%!     actual = feval(['ricemath.acoustics.', names{column}], input);
%!     assert(typecast(actual, 'uint8'), typecast(expected, 'uint8'));
%!     seen(1 + narrow, column) = seen(1 + narrow, column) + 1;
%! end
%! assert(all(seen(:) > 0));
%!test
%! band = ricemath.acoustics.band_edges(3, single([0, 1]));
%! assert(fieldnames(band), {'lower'; 'centre'; 'upper'});
%! assert(size(band.centre), [1, 2]);
%! assert(isa(band.centre, 'single'));
%! assert(ricemath.acoustics.band_index(3, band.centre), single([0, 1]));
%! assert(size(ricemath.acoustics.wavelength(zeros(0, 2), 1)), [0, 2]);
%!error <incompatible input shapes> ricemath.acoustics.wavelength(ones(2), ones(3))
%!error <integer argument> ricemath.acoustics.band_edges(3.5, 0)
%!error <integer argument> ricemath.acoustics.band_edges(3, 2^31)
%!error <full real> ricemath.acoustics.wavelength(1i, 1)
%!error <wrong number> ricemath_acoustics_mex('wavelength', 1)
%!test
%! % Exercise the generator in a scratch tree; checked-in output stays untouched.
%! [found, ~] = system('python3 -c "" 2>&1');
%! if found ~= 0
%!     disp('SKIP: python3 is not installed');
%!     return;
%! end
%! script = ["import contextlib,io,runpy,sys,tempfile; from pathlib import Path; " ...
%!     "m=runpy.run_path('tools/matlab/gen_mex.py'); " ...
%!     "d=tempfile.TemporaryDirectory(dir='target/matlab'); p=Path(d.name); " ...
%!     "m['main'].__globals__['DEST']=p; sys.argv=['gen_mex.py']; " ...
%!     "assert m['main']()==0; sys.argv+=['--check']; assert m['main']()==0; " ...
%!     "f=p/'miss_hit.cfg'; f.write_text('edited'); " ...
%!     "o=io.StringIO(); c=contextlib.redirect_stdout(o); c.__enter__(); " ...
%!     "assert m['main']()==1; assert '-edited' in o.getvalue(); " ...
%!     "f.write_text(m['generate']()[0]['miss_hit.cfg']); " ...
%!     "(p/'stale.m').write_text('stale'); " ...
%!     "assert m['main']()==1; assert '-stale' in o.getvalue(); c.__exit__(None,None,None)"];
%! [status, output] = system(['python3 -I -c "', script, '"']);
%! assert(status, 0, output);
