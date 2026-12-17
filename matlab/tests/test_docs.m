function test_docs()
    % The document matlab.md matches the example script and the function list.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! text = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! blocks = regexp(text, '```matlab\n(.*?)```', 'tokens');
%! assert(any(cellfun(@(b) strcmp(strtrim(b{1}), strtrim(script)), blocks)));
%!test
%! text = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! position = strfind(text, marker);
%! assert(numel(position), 1);
%! rest = text(position + numel(marker):end);
%! block = regexp(rest, '```text\n(.*?)```', 'tokens', 'once');
%! expected = strsplit(strtrim(block{1}), '\n');
%! actual = strsplit(strtrim(evalc(fileread('matlab/examples/example.m'))), '\n');
%! assert(numel(actual), numel(expected));
%! for index = 1:numel(actual)
%!     assert(actual{index}, expected{index}, ...
%!            sprintf('output line %d differs from docs/matlab.md', index));
%! end
%!test
%! text = fileread('docs/matlab.md');
%! assert(~isempty(strfind(text, '<!-- user-page -->')));
%! assert(strncmp(text, '# ', 2));
%! cut = strfind(text, '## Technical notes');
%! body = text(1:cut(1) - 1);
%! banned = {'## Status', '## Why this route', '## Lint and tests', 'PLAN.md', 'dev-0', 'mutants'};
%! for index = 1:numel(banned)
%!     assert(isempty(strfind(body, banned{index})), banned{index});
%! end
%!test
%! text = fileread('docs/matlab.md');
%! fields = {'**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', ...
%!           '**Errors:**', '**Example:**', '**Method:**'};
%! parts = strsplit(text, [char(10) '### `']);
%! assert(numel(parts) > 35);
%! for index = 2:numel(parts)
%!     body = parts{index};
%!     section = strtok(body, char(10));
%!     stop = strfind(body, [char(10) '## ']);
%!     if ~isempty(stop)
%!         body = body(1:stop(1));
%!     end
%!     if strcmp(section, 'Other functions')
%!         continue
%!     end
%!     for field = 1:numel(fields)
%!         assert(~isempty(strfind(body, fields{field})), [section ' ' fields{field}]);
%!     end
%! end
%!test
%! text = fileread('docs/matlab.md');
%! [found, ~] = system('python3 -c "" 2>&1');
%! if found ~= 0
%!     disp('SKIP: python3 is not installed');
%!     return;
%! end
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), '\n');
%! for index = 1:numel(names)
%!     assert(~isempty(strfind(text, ['`', names{index}, '`'])), names{index});
%!     assert(~isempty(strfind(text, ['`rm_acoustics_', names{index}, '`'])), names{index});
%! end
