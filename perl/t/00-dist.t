package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use File::Find                qw(find);
use FindBin                   qw($Bin);
use Math::RiceMath::Acoustics ();

my $dist = "$Bin/..";
open my $manifest_file, '<', "$dist/MANIFEST" or croak "Cannot open MANIFEST: $!";
my @manifest;
while ( my $line = <$manifest_file> ) {
    chomp $line;
    push @manifest, $line;
}
close $manifest_file or croak "Cannot close MANIFEST: $!";

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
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

open my $cargo_file, '<', "$dist/../Cargo.toml" or croak "Cannot open Cargo.toml: $!";
my $version;
while ( my $line = <$cargo_file> ) {
    if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
        $version = $1;
        last;
    }
}
close $cargo_file or croak "Cannot close Cargo.toml: $!";
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Acoustics::VERSION, $version, 'Perl and Rust versions agree' );
ok( Math::RiceMath::Acoustics->can('import'), 'module loads with an exporter' );

done_testing;

1;
