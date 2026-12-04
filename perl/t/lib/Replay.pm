package Replay;
use 5.020;
use strict;
use warnings;
use Carp                      qw(croak);
use Scalar::Util              qw(blessed);
use Math::RiceMath::Acoustics ();

# Native runner order; trailing columns are integer positions in its flat inputs.
my @functions = map { [ split /\s+/xms, $_ ] } split /\n/xms, <<'FUNCTIONS';
db_from_power_ratio
db_from_amplitude_ratio
power_ratio_from_db
amplitude_ratio_from_db
db_sum
db_mean
db_difference
speed_of_sound_air
air_density
characteristic_impedance_air
wavelength
mass_law_normal
mass_law_diffuse
critical_frequency
exact_centre_frequency 0 1
band_edges 0 1
band_index 0
a_weighting
c_weighting
frequency_weighting 0
equivalent_level
exposure_level
exposure_level_from_leq
exceedance_level
absorption_area 0
mean_absorption_coefficient 0
sabine_reverberation_time
eyring_reverberation_time
millington_reverberation_time 3
schroeder_decay
decay_time 1
decay_time_between
clarity
definition
centre_time
molar_mass_humid_air
heat_capacity_ratio_humid_air
speed_of_sound_humid_air
humid_air_density
band_filter 0 1 2
exponential_mean_squares
max_time_weighted_level
peak_level
daily_exposure_level 1
noise_dose 4
allowed_duration
dose_to_twa
sabine_absorption_area
eyring_mean_coefficient
room_constant
critical_distance
direct_reverberant_level
schroeder_frequency
rectangular_mode_frequency 4 5 6
mode_count
modal_density
mean_free_path
fitzroy_reverberation_time
weighting_filter 0
sos_response_db
sos_filter 0
weighted_band_levels 0 1 2
weighted_total_level 0 1 2
FUNCTIONS

sub function_count { return scalar @functions; }

sub numbers {
    my ($text) = @_;
    return ()                                 if $text eq '-';
    croak 'Invalid native hexadecimal values' if $text !~ /\A[0-9a-f]{16}(?:,[0-9a-f]{16})*\z/xms;
    return map { unpack 'd<', scalar reverse pack 'H*', $_ } split /,/xms, $text;
}

sub result_bits {
    my ( $type, @values ) = @_;
    if ( $type eq 'f32' ) {

        # Explicit single-precision round trip, then widen to the runner's f64 format.
        @values = map { unpack 'f<', pack 'L<', unpack 'L<', pack 'f<', $_ } @values;
    }
    return @values ? join q{,}, map { sprintf '%016x', unpack 'Q<', pack 'd<', $_ } @values : '-';
}

sub fixture_rows {
    my $path = $ENV{RICEMATH_ACOUSTICS_RESULTS};
    croak 'RICEMATH_ACOUSTICS_RESULTS must name the native fixture results'
        if !defined $path || !length $path;
    open my $file, '<', $path or croak "Cannot open RICEMATH_ACOUSTICS_RESULTS: $!";
    my ( @rows, $end );
    while ( my $line = <$file> ) {
        chomp $line;
        if ( $line =~ /\AEND\ ([0-9]+)\z/xms ) {
            croak 'Duplicate END' if defined $end;
            $end = 0 + $1;
            next;
        }
        next if $line eq q{};
        my @row = split /\t/xms, $line, -1;
        croak 'Invalid R line or R after END'
            if defined $end || @row < 8 || @row > 9 || $row[0] ne 'R';
        croak 'Invalid precision'   if $row[1] ne 'f32' && $row[1] ne 'f64';
        croak 'Invalid function id' if $row[2] !~ /\A[0-9]+\z/xms || $row[2] >= @functions;
        croak 'Invalid status'      if $row[6] !~ /\A[0-9]+\z/xms;
        croak 'Invalid capacities'
            if length( $row[8] // q{} ) && $row[8] !~ /\A[0-9]+(?:,[0-9]+)*\z/xms;
        push @rows, \@row;
    }
    close $file or croak "Cannot close RICEMATH_ACOUSTICS_RESULTS: $!";
    croak 'Missing END count' if !defined $end;
    croak 'No R lines'        if !@rows;
    return ( \@rows, $end );
}

sub grouped {
    my ( $flat, $width ) = @_;
    my @flat = @{$flat};
    croak 'Incomplete native rows' if @flat % $width;
    return [ map { [ splice @flat, 0, $width ] } 1 .. ( @flat / $width ) ];
}

sub filter_arguments {
    my ( $id, $flat, $caps ) = @_;
    my @a = @{$flat};
    return ( @a, [ map { [ (0) x 6 ] } 1 .. ( $caps->[0] // 3 ) ] ) if $id == 58;
    return ( grouped( [ splice @a, 2 ], 6 ), @a )                   if $id == 59;
    my $n     = shift @a;
    my $sos   = grouped( [ splice @a, 0, 6 * $n ], 6 );
    my $state = grouped( [ splice @a, 0, 2 * $n ], 2 );
    my $size  = $caps->[1] // $n;
    push @{$state}, [ 0, 0 ] while @{$state} < $size;
    splice @{$state}, $size;
    return ( $sos, $state, [@a], [ (0) x ( $caps->[0] // @a ) ] );
}

sub arguments {
    my ( $id, $flat, $caps ) = @_;
    my @a = @{$flat};
    my ( $name, @integers ) = @{ $functions[$id] };
    $a[$_] = int $a[$_] for @integers;
    return ( [@a] ) if $id == 4 || $id == 5;
    return ( [ splice @a, 1 ], @a ) if $id == 20 || $id == 23 || $id == 34 || $id == 42;
    return ( [ splice @a, 2 ], @a ) if $id == 21 || $id == 32 || $id == 33;
    return ( [ splice @a, 3 ], @a ) if $id == 41;
    return ( [ splice @a, 1, $a[0] ], [ splice @a, 1 ] ) if $id == 24 || $id == 25;

    if ( $id == 28 ) {
        my ( $volume, $speed, $attenuation, $n ) = splice @a, 0, 4;
        return ( $volume, [ splice @a, 0, $n ], [@a], $speed, $attenuation );
    }
    return ( [@a], [ (0) x ( $caps->[0] // @a ) ] )                               if $id == 29;
    return ( [ splice @a, 2 ], @a, [ (0) x ( @{$flat} - 2 ) ] )                   if $id == 30;
    return ( [ splice @a, 3 ], @a, [ (0) x ( @{$flat} - 3 ) ] )                   if $id == 31;
    return ( @a, [ map { [ (0) x 6 ] } 1 .. ( $caps->[0] // 4 ) ] )               if $id == 39;
    return ( [ splice @a, 2 ], @a, [ (0) x ( $caps->[0] // ( @{$flat} - 2 ) ) ] ) if $id == 40;
    if ( $id == 43 || $id == 44 ) {
        my @scalars = splice @a, 0, $id == 43 ? 1 : 4;
        my $n       = shift @a;
        return ( [ splice @a, 0, $n ], [@a], @scalars );
    }
    return ( [ @a[ 1 .. 3 ] ], [ @a[ 4 .. 6 ] ], $a[0] )              if $id == 53;
    return ( $a[0], [ @a[ 2 .. 4 ] ], [ @a[ 5 .. 7 ] ], $a[1] )       if $id == 57;
    return filter_arguments( $id, \@a, $caps )                        if $id >= 58 && $id <= 60;
    return ( @a[ 0 .. 2 ], [ @a[ 3 .. $#a ] ], [ (0) x ( @a - 3 ) ] ) if $id == 61;
    return ( @a[ 0 .. 2 ], [ @a[ 3 .. $#a ] ] )                       if $id == 62;
    return @a;
}

sub call_row {
    my ($row) = @_;
    my ( $tag, $type, $id, $case, $input, $expected, $status, $field, $cap ) = @{$row};
    my @flat     = numbers($input);
    my @args     = arguments( $id, \@flat, [ split /,/xms, $cap // q{} ] );
    my $name     = $functions[$id][0] . ( $type eq 'f32' ? '_f32' : q{} );
    my $function = Math::RiceMath::Acoustics->can($name) or croak "Missing public function $name";
    my ( $value, $error );
    {
        local $@ = q{};
        eval { $value = $function->(@args); 1 } or $error = $@;
    }
    if ($error) {
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::Acoustics::Error');
        return ( $error->status, $error->field || '-', '-' );
    }
    my @values
        = $id == 15                           ? @{$value}{qw(lower centre upper)}
        : $id == 39 || $id == 58              ? map { @{$_} } @{ $args[-1] }[ 0 .. $value - 1 ]
        : $id == 60                           ? ( @{ $args[-1] }, map { @{$_} } @{ $args[1] } )
        : $id == 29 || $id == 40 || $id == 61 ? @{ $args[-1] }
        :                                       ($value);
    return ( 0, '-', result_bits( $type, @values ) );
}

sub compare_row {
    my ($row)    = @_;
    my @actual   = call_row($row);
    my @expected = @{$row}[ 6, 7, 5 ];
    return if join( "\t", @actual ) eq join "\t", @expected;
    return "$row->[3] $row->[1] $functions[$row->[2]][0]: want @expected; got @actual";
}
1;
__END__
=head1 NAME

Replay - Test helper for native fixture replay through the public Perl API

=cut
