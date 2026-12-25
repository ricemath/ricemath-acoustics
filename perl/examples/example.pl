package main;
use 5.020;
use strict;
use warnings;
use Carp                      qw(croak);
use Math::RiceMath::Acoustics qw(
    db_sum speed_of_sound_air wavelength absorption_area
    db_from_power_ratio
);

printf "Combined level: %.3f dB\n",       db_sum( [ 60, 60 ] );
printf "Dry-air speed: %.3f m/s\n",       speed_of_sound_air(293.15);
printf "Wavelength at 1000 Hz: %.3f m\n", wavelength( 343, 1000 );
printf "Wavelength at 500 Hz: %.3f m\n",  wavelength( 343, 500 );
printf "Absorption area: %.3f m2\n",      absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] );

my $error;
{
    local $@ = q{};
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
}
if ( ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput') ) {
    printf "Caught error: %s (%s)\n", $error->kind_name, $error->field;
}
else {
    croak $error // 'Expected InvalidInput';
}

1;
