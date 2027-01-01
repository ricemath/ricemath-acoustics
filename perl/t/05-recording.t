package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Recording                 ();
use Math::RiceMath::Acoustics qw(
    band_bank_accumulate band_bank_design band_bank_levels calibration_factor
    calibration_level_u channel_weights highest_band_index integrated_loudness
    k_weighting_design loudness_from_power loudness_from_power_u momentary_loudness_series
    programme_loudness recording_band_levels recording_level_series recording_total_level
    segment_length segment_powers short_term_loudness_series weighted_energy_accumulate
    windowed_loudness
);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
my $found = Math::RiceMath::Acoustics::FFI::find_library();
plan( skip_all => 'native library is absent on this machine' ) if !$found->{path};

my $tau = 8 * atan2( 1, 1 );

sub rows {
    my ($file) = @_;
    open my $handle, '<', "$Bin/../../tests/data/$file" or croak "Cannot open $file: $!";
    my @rows;
    while ( my $line = <$handle> ) {
        chomp $line;
        next if $line =~ /\A\#/xms || $line =~ /\Afunction\t/xms;
        my ( $name, $args, $oracle ) = split /\t/xms, $line;
        push @rows, [ $name, [ split /;/xms, $args ], $oracle ];
    }
    close $handle or croak "Cannot close $file: $!";
    return @rows;
}

sub near {
    my ( $got, $want, $bound ) = @_;
    my $scale = abs($want) > 1 ? abs $want : 1;
    return abs( $got - $want ) <= $bound * $scale;
}

sub list {
    my ($text) = @_;
    return map { $_ + 0 } split /:/xms, $text;
}

sub weights_of {
    my ($layout) = @_;
    my $w        = [ (0) x 6 ];
    my $n        = channel_weights( $layout, $w );
    return [ @{$w}[ 0 .. $n - 1 ] ];
}

# The synthetic planar channels of the generator.
sub channels {
    my ( $fs, $count, $freq, $amps, $gains ) = @_;
    my $seg = segment_length($fs);
    my @all;
    for my $c ( 0 .. $count - 1 ) {
        my @one;
        for my $i ( 0 .. $seg * @{$gains} - 1 ) {
            push @one,
                $amps->[$c] * $gains->[ int( $i / $seg ) ] *
                sin( $tau * ( $freq + 137 * $c ) * $i / $fs );
        }
        push @all, \@one;
    }
    return \@all;
}

sub chain {
    my ($a) = @_;
    my ( $fs, $layout ) = ( $a->[0] + 0, int $a->[1] );
    my $w = weights_of($layout);
    my $chans
        = channels( $fs, scalar @{$w}, $a->[2] + 0, [ list( $a->[3] ) ], [ list( $a->[4] ) ] );
    my $frames = @{ $chans->[0] };
    my $out    = [ (0) x ( int( $frames / segment_length($fs) ) + 1 ) ];
    my $state  = [ map { [ 0, 0, 0, 0 ] } @{$w} ];
    my $n = segment_powers( [ map { @{$_} } @{$chans} ], $frames, scalar @{$w}, $w, $fs, $state,
        $out );
    return ( $fs, $layout, $chans, [ @{$out}[ 0 .. $n - 1 ] ] );
}

sub loudness_row {
    my ( $name, $a ) = @_;
    my $out = [ (0) x 64 ];
    return weights_of( int $a->[0] )->[ int $a->[1] ] if $name eq 'channel_weights';
    return segment_length( $a->[0] + 0 )              if $name eq 'segment_length';
    if ( $name eq 'k_weighting_design' ) {
        my $k = [ (0) x 12 ];
        k_weighting_design( $a->[0] + 0, $k );
        return $k->[ 6 * int( $a->[1] ) + int $a->[2] ];
    }
    return ( chain($a) )[3][ int $a->[5] ] if $name eq 'segment_powers';
    if ( $name eq 'programme_loudness' ) {
        my ( $fs, $layout, $chans ) = chain($a);
        return programme_loudness(
            $layout,
            [ map { @{$_} } @{$chans} ],
            scalar @{ $chans->[0] },
            $fs, $out
        );
    }
    return loudness_from_power( $a->[0] + 0 )                if $name eq 'loudness_from_power';
    return loudness_from_power_u( $a->[0] + 0, $a->[1] + 0 ) if $name eq 'loudness_from_power_u';
    my @v = map { $_ + 0 } @{$a};
    if ( $name eq 'windowed_loudness' ) {
        windowed_loudness( [ @v[ 2 .. $#v ] ], int $v[0], $out );
        return $out->[ int $v[1] ];
    }
    if ( $name eq 'momentary_loudness_series' ) {
        momentary_loudness_series( [ @v[ 1 .. $#v ] ], $out );
        return $out->[ int $v[0] ];
    }
    if ( $name eq 'short_term_loudness_series' ) {
        short_term_loudness_series( [ @v[ 1 .. $#v ] ], $out );
        return $out->[ int $v[0] ];
    }
    return integrated_loudness( \@v );
}

sub band_row {
    my ( $name, $a ) = @_;
    my $order = int $a->[2];
    my $sos   = [ map { [ (0) x 6 ] } 1 .. $order ];
    my $state = [ map { [ 0, 0 ] } 1 .. $order ];
    my $out   = [0];
    my @s     = @{$a}[ 6 .. $#{$a} ];
    if ( $name eq 'band_bank_accumulate' ) {
        band_bank_design( int $a->[0], int $a->[1], $order, $a->[3], $sos );
        band_bank_accumulate( $order, $sos, $state, \@s, $a->[4], $out );
    }
    else {
        recording_band_levels(
            int $a->[0], int $a->[1], $order, \@s,    $a->[3],
            $a->[4],     $a->[5],     $sos,   $state, $out
        );
    }
    return $out->[0];
}

sub total_row {
    my ( $name, $a ) = @_;
    my @a = @{$a};
    my ( $sos, $state ) = ( [ map { [ (0) x 6 ] } 1 .. 3 ], [ map { [ 0, 0 ] } 1 .. 3 ] );
    return weighted_energy_accumulate( [], [], [ @a[ 1 .. $#a ] ], $a[0], 0 )
        if $name eq 'weighted_energy_accumulate';
    return recording_total_level( 2, [ @a[ 3 .. $#a ] ], $a[0], $a[1], $a[2], $sos, $state )
        if $name eq 'recording_total_level';
    my @s   = @a[ 4 .. $#a ];
    my $out = [ (0) x @s ];
    recording_level_series( 2, \@s, $a[0], $a[1], $a[3], $a[2], $sos, $state, $out );
    return $out->[-1];
}

# Given a row of recording.tsv, then the function of the row gives its result and a bound.
sub recording_row {
    my ( $name, $n ) = @_;
    my @n = @{$n};
    if ( $name eq 'band_bank_design' ) {
        my $sos = [ map { [ (0) x 6 ] } 1 .. $n[2] ];
        band_bank_design( int $n[0], int $n[1], int $n[2], $n[3], $sos );
        return ( $sos->[ int $n[4] ][ int $n[5] ], 1e-12 );
    }
    return ( band_row( $name, \@n ), 1e-9 )
        if $name eq 'band_bank_accumulate' || $name eq 'recording_band_levels';
    if ( $name eq 'band_bank_levels' ) {
        my $out = [0];
        band_bank_levels( [ $n[0] ], int $n[1], $n[2], $out );
        return ( $out->[0], 1e-9 );
    }
    return ( calibration_factor( [ @n[ 1 .. $#n ] ], $n[0] ), 1e-9 )
        if $name eq 'calibration_factor';
    return ( calibration_level_u( $n[0], $n[1] ),    1e-9 ) if $name eq 'calibration_level_u';
    return ( highest_band_index( int $n[0], $n[1] ), 1e-9 ) if $name eq 'highest_band_index';
    return ( total_row( $name, \@n ),                1e-9 );
}

# Given the loudness rows, when replayed, then each matches the oracle to 1e-9.
my @loudness = rows('loudness.tsv');
ok( @loudness > 90, 'loudness rows were read' );
for my $row (@loudness) {
    my ( $name, $a, $want ) = @{$row};
    ok( near( loudness_row( $name, $a ), $want, 1e-9 ), join q{ }, $name, @{$a} );
}

# Given the recording rows, when replayed, then each matches the oracle.
my @recording = rows('recording.tsv');
ok( @recording > 100, 'recording rows were read' );
for my $row (@recording) {
    my ( $name, $a, $want ) = @{$row};
    my @n = map { $_ + 0 } @{$a};
    my ( $got, $bound ) = recording_row( $name, \@n );
    ok( near( $got, $want, $bound ), join q{ }, $name, @{$a} );
}

# Given an invalid input, when a new function is called, then the caller gets the error.
my @invalid = (
    [ loudness_from_power => sub { loudness_from_power(-1) } ],
    [ segment_length      => sub { segment_length(0) } ],
    [ integrated_loudness => sub { integrated_loudness( [] ) } ],
    [ calibration_factor  => sub { calibration_factor( [ 0, 0 ], 1 ) } ],
    [ highest_band_index  => sub { highest_band_index( 0, 48000 ) } ],
    [ channel_weights     => sub { channel_weights( 99, [ (0) x 6 ] ) } ],
    [ k_weighting_design  => sub { k_weighting_design( 48000, [0] ) } ],
);
for my $case (@invalid) {
    ok( dies { $case->[1]->() }, "$case->[0] dies on invalid input" );
}

# Given the C header, when the exports are read, then each function of it is exported.
sub missing_names {
    my ( $exports, $text ) = @_;
    if ( !defined $text ) {
        open my $handle, '<', "$Bin/../../capi/include/ricemath_acoustics.h"
            or croak "Cannot open header: $!";
        $text = do { local $/ = undef; <$handle> };
        close $handle or croak "Cannot close header: $!";
    }
    my @names    = $text =~ /\brm_acoustics_(\w+)\(/xmsg;
    my %declared = map { $_ => 1 } @names;
    my %have     = map { $_ => 1 } @{$exports};
    my %except   = (
        error_kind             => 'the error classes of the module give the kind',
        error_kind_name        => 'the error classes of the module give the kind name',
        version                => 'the module variable $VERSION gives the version',
        level_sum_and_distance => 'It gives a record of several results; '
            . 'the single functions that it joins are in this language.',
    );
    my %seen;
    my @missing;

    for my $name (@names) {

        # The forms of this language come with its own task; require a declared plain function.
        next if $name =~ /\A(.+)_(?:ratio|i64)\z/xms && $declared{$1};
        $name =~ s/_f32\z//xms;
        next if $seen{$name}++ || $except{$name};

        # Forms with an uncertainty are the propagate forms of the module (t/04-uncertain.t).
        next
            if $name =~ /_(?:propagate|u)\z/xms
            && $name !~ /\A(?:calibration_level_u|loudness_from_power_u)\z/xms;
        push @missing, grep { !$have{$_} } $name, $name . '_f32';
    }
    return \@missing;
}
is( missing_names( \@Math::RiceMath::Acoustics::EXPORT_OK ), [], 'no header function is missing' );
my @without = grep { $_ ne 'segment_powers' } @Math::RiceMath::Acoustics::EXPORT_OK;
is( missing_names( \@without ), ['segment_powers'], 'a missing function is named' );

# Given C number forms, when coverage runs, then only forms with a plain function are exempt.
my $form_header = join "\n",
    map {"int32_t rm_acoustics_$_(void);"}
    qw(segment_length segment_length_f32 segment_length_ratio segment_length_i64);
is( missing_names( [qw(segment_length segment_length_f32)], $form_header ),
    [], 'ratio and integer forms have a deferred language binding' );
is( missing_names( ['segment_length_f32'], $form_header ),
    ['segment_length'], 'number forms do not exempt a missing plain function' );
is( missing_names( ['segment_length'], $form_header ),
    ['segment_length_f32'], 'number forms do not exempt a missing float function' );
for my $suffix (qw(ratio i64)) {
    is( missing_names( [], "int32_t rm_acoustics_unknown_$suffix(void);" ),
        [ "unknown_$suffix", "unknown_${suffix}_f32" ],
        "a $suffix ending without a plain function is not exempt"
    );
}
done_testing;
1;
