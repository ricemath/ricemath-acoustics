package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use File::Find                qw(find);
use FindBin                   qw($Bin);
use Math::RiceMath::Acoustics ();
use version                   ();

my $dist     = "$Bin/..";
my $metadata = qr/(?:META[.](?:yml|json)|MYMETA[.].*)/xms;
open my $manifest_file, '<', "$dist/MANIFEST" or croak "Cannot open MANIFEST: $!";
my @manifest;
while ( my $line = <$manifest_file> ) {
    chomp $line;
    $line =~ s/\s+.*\z//xms;
    push @manifest, $line if length $line && $line !~ /\A$metadata\z/xms;
}
close $manifest_file or croak "Cannot close MANIFEST: $!";

my $generated = qr/(?:$metadata|Makefile|pm_to_blib|MANIFEST[.]bak)/xms;
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            return if $File::Find::name =~ m{/$generated\z}xms;
            return if $File::Find::name =~ m{/blib/}xms;
            my $relative = substr $File::Find::name, length($dist) + 1;
            push @files, $relative;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

my $cargo = "$dist/../Cargo.toml";
if ( -f $cargo ) {
    open my $cargo_file, '<', $cargo or croak "Cannot open Cargo.toml: $!";
    my $version;
    while ( my $line = <$cargo_file> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo_file or croak "Cannot close Cargo.toml: $!";
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl_version = $Math::RiceMath::Acoustics::VERSION ) =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl and Rust versions agree' );
}
ok( version::is_strict($Math::RiceMath::Acoustics::VERSION), 'VERSION is a strict CPAN version' );
ok( Math::RiceMath::Acoustics->can('import'),                'module loads with an exporter' );

check_release_workflow($dist);

done_testing;

sub check_release_workflow {
    my ($distribution) = @_;
    my $workflow = "$distribution/../.github/workflows/cpan.yml";
    return if !-f $workflow;

    open my $workflow_file, '<', $workflow or croak "Cannot open cpan.yml: $!";
    my $yml = do { local $/ = undef; <$workflow_file> };
    close $workflow_file or croak "Cannot close cpan.yml: $!";
    my ($test_job)    = $yml =~ /^\x20{2}test:\n(.*?)^\x20{2}publish:/xms;
    my ($publish_job) = $yml =~ /^\x20{2}publish:\n(.*)\z/xms;
    ok( defined $test_job && defined $publish_job, 'cpan.yml has a test job and a publish job' );
    like( $yml, qr/'v[*]'/xms,                  'cpan.yml triggers on tags v*' );
    like( $yml, qr/'perl-v[*]'/xms,             'cpan.yml triggers on tags perl-v*' );
    like( $yml, qr/^\s+workflow_dispatch:/xms,  'cpan.yml triggers on workflow_dispatch' );
    like( $yml, qr/ricemath-acoustics-capi/xms, 'cpan.yml builds the C library' );
    like( $yml, qr/RICEMATH_ACOUSTICS_LIB/xms,  'cpan.yml tests against the C library' );
    like(
        $yml,
        qr{fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Acoustics-}xms,
        'cpan.yml checks MetaCPAN for duplicates'
    );
    like( $yml, qr/environment:\s*cpan\s*$/xms, 'cpan.yml uses environment cpan' );
    ok( defined $publish_job
            && $publish_job =~ /if:\s*github[.]event_name\s*==\s*'push'/xms
            && $publish_job =~ /startsWith\(github[.]ref,\s*'refs\/tags\/v'\)/xms
            && $publish_job =~ /startsWith\(github[.]ref,\s*'refs\/tags\/perl-v'\)/xms,
        'publish job runs only on tag pushes'
    );
    ok( defined $publish_job && $publish_job =~ /cpan-upload/xms, 'publish job runs cpan-upload' );
    ok( defined $test_job    && $test_job    !~ /cpan-upload/xms, 'test job never uploads' );
    return;
}

1;
