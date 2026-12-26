package Recording;
use 5.020;
use strict;
use warnings;

# The recording and loudness functions that the C header holds and that the native fixture
# catalog does not replay: t/05-recording.t checks them against tests/data.
my @names = qw(band_bank_accumulate band_bank_design band_bank_levels calibration_factor
    calibration_level_u channel_weights highest_band_index integrated_loudness
    k_weighting_design loudness_from_power loudness_from_power_u momentary_loudness_series
    programme_loudness recording_band_levels recording_level_series recording_total_level
    segment_length segment_powers short_term_loudness_series weighted_energy_accumulate
    windowed_loudness);

sub names { return @names; }
1;

__END__

=head1 NAME

Recording - names of the recording and loudness functions for the tests

=head1 DESCRIPTION

This test helper gives the names of the functions that t/05-recording.t checks
against the reference data.

=cut
