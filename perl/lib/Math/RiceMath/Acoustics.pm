package Math::RiceMath::Acoustics;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Acoustics::FFI ();
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ qw(speed_of_sound_air rm_acoustics_speed_of_sound_air temperature) ],
    [ qw(air_density rm_acoustics_air_density temperature pressure) ],
    [ qw(molar_mass_humid_air rm_acoustics_molar_mass_humid_air vapour_fraction) ],
    [ qw(heat_capacity_ratio_humid_air rm_acoustics_heat_capacity_ratio_humid_air vapour_fraction) ],
    [ qw(speed_of_sound_humid_air rm_acoustics_speed_of_sound_humid_air temperature vapour_fraction) ],
    [ qw(humid_air_density rm_acoustics_humid_air_density temperature pressure vapour_fraction) ],
    [ qw(characteristic_impedance_air rm_acoustics_characteristic_impedance_air temperature pressure) ],
    [ qw(wavelength rm_acoustics_wavelength speed frequency) ],
    [ qw(exact_centre_frequency rm_acoustics_exact_centre_frequency fraction index) ],
    [ qw(band_edges rm_acoustics_band_edges fraction index) ],
    [ qw(band_index rm_acoustics_band_index fraction frequency) ],
    [ qw(band_filter rm_acoustics_band_filter fraction index order sample_rate sos) ],
    [ qw(clarity rm_acoustics_clarity impulse sample_rate early_time) ],
    [ qw(definition rm_acoustics_definition impulse sample_rate early_time) ],
    [ qw(centre_time rm_acoustics_centre_time impulse sample_rate) ],
    [ qw(db_from_power_ratio rm_acoustics_db_from_power_ratio ratio) ],
    [ qw(db_from_amplitude_ratio rm_acoustics_db_from_amplitude_ratio ratio) ],
    [ qw(power_ratio_from_db rm_acoustics_power_ratio_from_db level) ],
    [ qw(amplitude_ratio_from_db rm_acoustics_amplitude_ratio_from_db level) ],
    [ qw(db_sum rm_acoustics_db_sum levels) ],
    [ qw(db_mean rm_acoustics_db_mean levels) ],
    [ qw(db_difference rm_acoustics_db_difference total background) ],
    [ qw(schroeder_decay rm_acoustics_schroeder_decay impulse out) ],
    [ qw(decay_time rm_acoustics_decay_time impulse sample_rate range scratch) ],
    [ qw(decay_time_between rm_acoustics_decay_time_between impulse sample_rate start_db end_db scratch) ],
    [ qw(equivalent_level rm_acoustics_equivalent_level pressures reference) ],
    [ qw(exposure_level rm_acoustics_exposure_level pressures sample_rate reference) ],
    [ qw(exposure_level_from_leq rm_acoustics_exposure_level_from_leq leq duration) ],
    [ qw(exceedance_level rm_acoustics_exceedance_level levels percent) ],
    [ qw(exponential_mean_squares rm_acoustics_exponential_mean_squares pressures sample_rate time_constant out) ],
    [ qw(max_time_weighted_level rm_acoustics_max_time_weighted_level pressures sample_rate time_constant reference) ],
    [ qw(peak_level rm_acoustics_peak_level pressures reference) ],
    [ qw(daily_exposure_level rm_acoustics_daily_exposure_level levels durations reference_duration) ],
    [ qw(noise_dose rm_acoustics_noise_dose levels durations criterion_level criterion_duration exchange_rate threshold) ],
    [ qw(allowed_duration rm_acoustics_allowed_duration level criterion_level criterion_duration exchange_rate) ],
    [ qw(dose_to_twa rm_acoustics_dose_to_twa dose criterion_level exchange_rate) ],
 );
for my $row (@functions) {
    for my $suffix ( q{}, '_f32' ) {
        my ($name, $c_name, @args) = @{$row};
        push @EXPORT_OK, $name . $suffix;
        Math::RiceMath::Acoustics::FFI::install($name . $suffix, $c_name . $suffix, \@args);
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Acoustics - Acoustics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Acoustics qw(speed_of_sound_air);
    my $speed = speed_of_sound_air(293.15);

=head1 FUNCTIONS

Functions use SI units and dB. Each C<_f32> twin rounds inputs and outputs to
single precision. Arrays are array references; C<sos> is an array of six-element
array references. Mutable arrays (C<out>, C<scratch>, C<sos>, exceedance C<levels>)
are updated in place, including scratch changes on error. Buffer functions return
undef; C<band_filter> returns the section count. Other functions return a scalar,
except C<band_edges>, which returns a hash with C<lower>, C<centre>, C<upper>.
Decay C<range> codes are EarlyDecay=0, T20=1, T30=2.

=over

=item speed_of_sound_air, speed_of_sound_air_f32(temperature)

=item air_density, air_density_f32(temperature, pressure)

=item molar_mass_humid_air, molar_mass_humid_air_f32(vapour_fraction)

=item heat_capacity_ratio_humid_air, heat_capacity_ratio_humid_air_f32(vapour_fraction)

=item speed_of_sound_humid_air, speed_of_sound_humid_air_f32(temperature, vapour_fraction)

=item humid_air_density, humid_air_density_f32(temperature, pressure, vapour_fraction)

=item characteristic_impedance_air, characteristic_impedance_air_f32(temperature, pressure)

=item wavelength, wavelength_f32(speed, frequency)

=item exact_centre_frequency, exact_centre_frequency_f32(fraction, index)

=item band_edges, band_edges_f32(fraction, index)

=item band_index, band_index_f32(fraction, frequency)

=item band_filter, band_filter_f32(fraction, index, order, sample_rate, sos)

=item clarity, clarity_f32(impulse, sample_rate, early_time)

=item definition, definition_f32(impulse, sample_rate, early_time)

=item centre_time, centre_time_f32(impulse, sample_rate)

=item db_from_power_ratio, db_from_power_ratio_f32(ratio)

=item db_from_amplitude_ratio, db_from_amplitude_ratio_f32(ratio)

=item power_ratio_from_db, power_ratio_from_db_f32(level)

=item amplitude_ratio_from_db, amplitude_ratio_from_db_f32(level)

=item db_sum, db_sum_f32(levels)

=item db_mean, db_mean_f32(levels)

=item db_difference, db_difference_f32(total, background)

=item schroeder_decay, schroeder_decay_f32(impulse, out)

=item decay_time, decay_time_f32(impulse, sample_rate, range, scratch)

=item decay_time_between, decay_time_between_f32(impulse, sample_rate, start_db, end_db, scratch)

=item equivalent_level, equivalent_level_f32(pressures, reference)

=item exposure_level, exposure_level_f32(pressures, sample_rate, reference)

=item exposure_level_from_leq, exposure_level_from_leq_f32(leq, duration)

=item exceedance_level, exceedance_level_f32(levels, percent)

=item exponential_mean_squares, exponential_mean_squares_f32(pressures, sample_rate, time_constant, out)

=item max_time_weighted_level, max_time_weighted_level_f32(pressures, sample_rate, time_constant, reference)

=item peak_level, peak_level_f32(pressures, reference)

=item daily_exposure_level, daily_exposure_level_f32(levels, durations, reference_duration)

=item noise_dose, noise_dose_f32(levels, durations, criterion_level, criterion_duration, exchange_rate, threshold)

=item allowed_duration, allowed_duration_f32(level, criterion_level, criterion_duration, exchange_rate)

=item dose_to_twa, dose_to_twa_f32(dose, criterion_level, exchange_rate)

=back

=head1 ERRORS

Nonzero C statuses throw a Math::RiceMath::Acoustics::Error subclass. Accessors
provide status, kind, kind_name, field, reason, position (zero-based C parameter,
including lengths), and optional numeric detail fields. Unset numbers are undef.
LibraryNotFound names the environment override and repository fallback paths.
Set RICEMATH_ACOUSTICS_LIB before loading to select a shared library.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
