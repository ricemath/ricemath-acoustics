function test_part1()
    % Test the generated scalar gateway, broadcasting and error identifiers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(strcmp(ricemath.acoustics.version(), '0.1.0'));
%!test
%! names = ricemath_acoustics_mex('functions');
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listing), '\n')), sort(names'));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+acoustics', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end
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
