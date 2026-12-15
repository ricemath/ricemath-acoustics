function archive = build_pkg(out_dir, mex_file)
    % Build ricemath-acoustics-<version>.tar.gz in out_dir; write nothing into the tree.
    % Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    root = fullfile(here, '..', '..');
    text = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(text, 'Version: *([^\n]+)', 'tokens', 'once'){1};
    name = 'ricemath-acoustics';
    stage = fullfile(out_dir, 'stage', name);
    inst = fullfile(stage, 'inst');
    mkdir(fullfile(inst, '+ricemath'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath', '+acoustics'), ...
             fullfile(inst, '+ricemath', '+acoustics'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    command = ['python3 -I ', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), ' --list'];
    [status, listing] = system(command);
    if status ~= 0
        error('build_pkg:list', 'cannot list the functions');
    end
    names = strsplit(strtrim(listing), '\n');
    handle = fopen(fullfile(stage, 'INDEX'), 'w');
    fprintf(handle, 'ricemath-acoustics >> acoustics\nacoustics\n');
    fprintf(handle, '  ricemath.acoustics.%s\n', names{:});
    fclose(handle);
    archive = fullfile(out_dir, [name, '-', version, '.tar.gz']);
    [status, output] = system(['tar -czf "', archive, '" -C "', fullfile(out_dir, 'stage'), ...
                               '" ', name]);
    if status ~= 0
        error('build_pkg:tar', '%s', output);
    end
end
