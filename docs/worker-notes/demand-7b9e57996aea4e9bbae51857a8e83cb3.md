Plan: fix perlcritic findings in perl/ (strict/warnings override, open, die->croak) and remove stray .git-msg-tmp/msg.txt. Then run tools/gate.sh.
Found: perlcritic (perl/.perlcriticrc) already reports "source OK" for all perl files at this head. Removed tracked .git-msg-tmp/msg.txt (git rm).
tools/gate.sh needs approval in this session and was refused; not run here. Stopping.
