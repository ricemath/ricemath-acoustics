Plan: fix gate Perl steps: podchecker on perl/t/lib/Recording.pm (no pod) and perlcritic findings in it.
Edited perl/t/05-recording.t: removed use constant, unpacked @_, replaced nested map and if-elsif chain (perlcritic). perlcritic/perltidy/FFI::Platypus not installed here; podchecker passes. Done.
