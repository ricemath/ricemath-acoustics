function test_docs()
    % The document matlab.md matches the example script and the function list.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! text = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! blocks = regexp(text, '```matlab\n(.*?)```', 'tokens');
%! assert(any(cellfun(@(b) strcmp(b{1}, script), blocks)));
%!test
%! text = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! position = strfind(text, marker);
%! assert(numel(position), 1);
%! rest = text(position + numel(marker):end);
%! block = regexp(rest, '```text\n(.*?)```', 'tokens', 'once');
%! expected = strsplit(strtrim(block{1}), '\n');
%! addpath('matlab/examples');
%! actual = strsplit(strtrim(evalc('example')), '\n');
%! rmpath('matlab/examples');
%! assert(numel(actual), numel(expected));
%! for index = 1:numel(actual)
%!     assert(actual{index}, expected{index}, ...
%!            sprintf('output line %d differs from docs/matlab.md', index));
%! end
%!test
%! text = fileread('docs/matlab.md');
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), '\n');
%! for index = 1:numel(names)
%!     assert(~isempty(strfind(text, ['`', names{index}, '`'])), names{index});
%!     assert(~isempty(strfind(text, ['`rm_acoustics_', names{index}, '`'])), names{index});
%! end
