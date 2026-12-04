package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Acoustics qw(speed_of_sound_air);

ok( speed_of_sound_air(293.15) > 300, 'air binding exists' );
done_testing;
1;
