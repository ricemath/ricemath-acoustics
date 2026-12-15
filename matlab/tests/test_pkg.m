function test_pkg()
    % The Octave package is built, installed in a temporary prefix and loaded.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function cleanup_pkg(work, old_prefix, old_confirm, old_path, old_dir)
%! cd(old_dir);
%! path(old_path);
%! pkg('prefix', old_prefix);
%! confirm_recursive_rmdir(false);
%! rmdir(work, 's');
%! confirm_recursive_rmdir(old_confirm);
%!endfunction
%!test
%! old_path = path(); old_dir = pwd();
%! addpath('matlab/pkg');
%! entries = strsplit(path(), pathsep());
%! for index = 1:numel(entries)
%!     entries{index} = make_absolute_filename(entries{index});
%! end
%! path(strjoin(entries, pathsep()));
%! work = tempname(); mkdir(work);
%! old_confirm = confirm_recursive_rmdir(false);
%! old_prefix = pkg('prefix');
%! cleanup = onCleanup(@() cleanup_pkg(work, old_prefix, old_confirm, old_path, old_dir));
%! archive = build_pkg(work, which('ricemath_acoustics_mex'));
%! assert(exist(archive, 'file'), 2);
%! prefix = fullfile(work, 'prefix'); mkdir(prefix);
%! pkg('prefix', prefix, fullfile(work, 'list.conf'));
%! pkg('install', '-local', archive);
%! pkg('load', 'ricemath-acoustics');
%! assert(ricemath.acoustics.wavelength(300, 100), 3);
%! pkg('unload', 'ricemath-acoustics');
%! pkg('uninstall', 'ricemath-acoustics');
