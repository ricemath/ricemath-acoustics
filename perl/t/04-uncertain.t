package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Acoustics qw(
    speed_of_sound_air air_density frequency_weighting a_weighting_f32
    eyring_reverberation_time db_from_power_ratio wavelength
);

plan( skip_all => 'C library not found' )
    if !defined &Math::RiceMath::Acoustics::speed_of_sound_air
    || dies { speed_of_sound_air(293.15) };

my %function = (
    speed_of_sound_air  => \&speed_of_sound_air,
    air_density         => \&air_density,
    wavelength          => \&wavelength,
    db_from_power_ratio => \&db_from_power_ratio,
);

sub close_to {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * ( abs($want) + 1e-300 );
}

# Given the plain call, when the argument is a number, then the result is a number.
is( speed_of_sound_air(293.15),
    speed_of_sound_air( { value => 293.15, std_dev => 0 } )->{value},
    'plain bits equal nominal bits'
);
ok( !ref speed_of_sound_air(293.15), 'plain call returns a plain number' );

# Given the reference file, when records have zero deviation, then the gradient equals the reference.
my $file = "$Bin/../../tests/data/uncertain_reference.tsv";
SKIP: {
    skip 'reference file not in this checkout', 1 if !-f $file;
    open my $fh, '<', $file or croak "open: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    my ( $checked, @bad ) = (0);
    for my $line (@lines) {
        next if $line =~ /\A\#/xms;
        chomp $line;
        my ( $name, $inputs, $partials ) = split /\t/xms, $line;
        my $code = $function{$name} or next;
        my @in   = split /,/xms, $inputs;
        my @want = split /,/xms, $partials;
        my $r    = $code->( map { { value => $_ + 0, std_dev => 0 } } @in );
        $checked++;
        push @bad, $name if $r->{std_dev} != 0;

        for my $i ( 0 .. $#want ) {
            push @bad, "$name:$i" if !close_to( $r->{gradient}[$i], $want[$i] );
        }
        my $plain = $code->( map { $_ + 0 } @in );
        push @bad, "$name:bits" if $plain != $r->{value};
    }
    ok( $checked > 0 && !@bad, "reference rows agree ($checked)" ) or diag("@bad");
}

# Given independent measured inputs, when propagated, then variance is the sum of squares.
my $r   = air_density( { value => 293.15, std_dev => 0.5 }, { value => 101325, std_dev => 100 } );
my $var = ( $r->{gradient}[0] * 0.5 )**2 + ( $r->{gradient}[1] * 100 )**2;
ok( close_to( $r->{std_dev}**2, $var ), 'variance equals sum of squared weighted deviations' );
my $mixed = air_density( 293.15, { value => 101325, std_dev => 100 } );
ok( close_to( $mixed->{std_dev}, abs( $mixed->{gradient}[1] ) * 100 ),
    'plain argument counts as exact' );

# Given the single-precision twin and frequency_weighting, when records are given, then they work.
is( scalar @{ a_weighting_f32( { value => 1000, std_dev => 1 } )->{gradient} }, 1, 'f32 gradient' );
is( scalar @{ frequency_weighting( 0, { value => 1000, std_dev => 1 } )->{gradient} },
    1, 'weighting code stays plain' );

# Given bad records, when called, then errors explain the reason.
like( dies { speed_of_sound_air( { value => 293.15, std_dev => -1 } ) },
    qr/std_dev/xms, 'negative std_dev' );
like( dies { speed_of_sound_air( { value => 293.15, std_dev => 9**9**9 } ) },
    qr/std_dev/xms, 'infinite std_dev' );
like( dies { speed_of_sound_air( { value => 293.15, std_dev => 'nan' } ) },
    qr/std_dev/xms, 'NaN std_dev' );
like(
    dies { speed_of_sound_air( bless {}, 'RiceMath::Uncertain' ) },
    qr/Uncertain.*correlations/xms,
    'Uncertain object'
);
like( dies { speed_of_sound_air( { value => -5, std_dev => 1 } ) },
    qr/temperature/xms, 'core error' );
like( dies { speed_of_sound_air( { value => 'x', std_dev => 1 } ) }, qr/value/xms, 'bad nominal' );

# Given an interval that leaves the range, when called, then carp reports near_limit.
{
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $near = speed_of_sound_air( { value => 1, std_dev => 1 } );
    ok( defined $near->{value}, 'full result near the limit' );
    like( "@warn", qr/near_limit.*temperature/xms, 'near_limit names the input' );
}

# Given a seam within two deviations, when the output is finite, then near_limit is reported.
{
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $near = eyring_reverberation_time( 100, 120, { value => 0.99, std_dev => 0.01 }, 343, 0 );
    ok( defined $near->{std_dev}, 'seam result is complete' );
    like( "@warn", qr/near_limit.*mean_coefficient/xms, 'near_limit at the seam' );
}

# Given a jump at the only output, when called, then an error is raised.
{
    my $e = dies { eyring_reverberation_time( 100, 120, { value => 1, std_dev => 0.1 }, 343, 0 ) };
    ok( $e && $e->can('kind_name') && $e->kind_name eq 'all_unavailable',
        'losing the only output is an error' );
}
done_testing;
1;
