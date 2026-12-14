package main;
use 5.020;
use strict;
use warnings;
use Carp               qw(croak);
use Cwd                qw(getcwd);
use ExtUtils::Manifest qw(manicheck filecheck);
use File::Copy         qw(copy);
use File::Find         qw(find);
use File::Path         qw(make_path);
use File::Spec         ();
use File::Temp         qw(tempdir);
use FindBin            qw($Bin);
use Test2::V0;

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

my $make = 'make';
my ($executable) = grep { -f $_ && -x $_ }
    map { File::Spec->catfile( $_, $make ) } File::Spec->path();
plan skip_all => "make is missing ($make)" if !$executable;

# Given the dist, when packaging runs, then every artifact stays in a temporary copy.
my $original  = getcwd();
my $source    = File::Spec->rel2abs("$Bin/..");
my $temporary = tempdir( 'acoustics-perl-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $relative    = File::Spec->abs2rel( $File::Find::name, $source );
            my $destination = File::Spec->catfile( $temporary, $relative );
            if ( -d $File::Find::name ) { make_path($destination); return; }
            copy( $File::Find::name, $destination ) or croak "Cannot copy $relative: $!";
        }
    },
    $source
);
chdir $temporary or croak "Cannot enter temporary dist: $!";
{
    local $SIG{ALRM} = sub { croak 'Distribution test exceeded 50 seconds'; };
    alarm 50;
    is( [ manicheck() ], [], 'every MANIFEST entry exists' );
    is( [ filecheck() ], [], 'every distribution file is listed' );
    for my $command ( [ $^X, 'Makefile.PL' ], [ $executable, 'distcheck' ],
        [ $executable, 'dist' ] )
    {
        open my $process, '-|', @{$command} or croak "Cannot run @{$command}: $!";
        my $output = do { local $/ = undef; <$process> };
        ok( close($process), "@{$command} succeeds" );
        unlike(
            $output,
            qr/Not[ ]in[ ]MANIFEST|No[ ]such[ ]file/xms,
            "@{$command} has no manifest omissions"
        );
    }
    alarm 0;
}
my @archives = glob 'Math-RiceMath-Acoustics-v0.1.1.tar.gz';
is( scalar @archives, 1, 'make dist creates one tarball' );
ok( @archives && -s $archives[0], 'distribution tarball is nonempty' );
chdir $original or croak "Cannot restore working directory: $!";
done_testing;
1;
