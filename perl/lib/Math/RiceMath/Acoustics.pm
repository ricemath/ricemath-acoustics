package Math::RiceMath::Acoustics;
use 5.020;
use strict;
use warnings;
use Exporter                       qw(import);
use Math::RiceMath::Acoustics::FFI ();
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my @functions = map { [ split /\s+/xms, $_ ] } split /\n/xms, <<'FUNCTIONS';
speed_of_sound_air rm_acoustics_speed_of_sound_air temperature
air_density rm_acoustics_air_density temperature pressure
molar_mass_humid_air rm_acoustics_molar_mass_humid_air vapour_fraction
heat_capacity_ratio_humid_air rm_acoustics_heat_capacity_ratio_humid_air vapour_fraction
speed_of_sound_humid_air rm_acoustics_speed_of_sound_humid_air temperature vapour_fraction
humid_air_density rm_acoustics_humid_air_density temperature pressure vapour_fraction
characteristic_impedance_air rm_acoustics_characteristic_impedance_air temperature pressure
wavelength rm_acoustics_wavelength speed frequency
exact_centre_frequency rm_acoustics_exact_centre_frequency fraction index
band_edges rm_acoustics_band_edges fraction index
band_index rm_acoustics_band_index fraction frequency
band_filter rm_acoustics_band_filter fraction index order sample_rate sos
clarity rm_acoustics_clarity impulse sample_rate early_time
definition rm_acoustics_definition impulse sample_rate early_time
centre_time rm_acoustics_centre_time impulse sample_rate
db_from_power_ratio rm_acoustics_db_from_power_ratio ratio
db_from_amplitude_ratio rm_acoustics_db_from_amplitude_ratio ratio
power_ratio_from_db rm_acoustics_power_ratio_from_db level
amplitude_ratio_from_db rm_acoustics_amplitude_ratio_from_db level
db_sum rm_acoustics_db_sum levels
db_mean rm_acoustics_db_mean levels
db_difference rm_acoustics_db_difference total background
schroeder_decay rm_acoustics_schroeder_decay impulse out
decay_time rm_acoustics_decay_time impulse sample_rate range scratch
decay_time_between rm_acoustics_decay_time_between impulse sample_rate start_db end_db scratch
equivalent_level rm_acoustics_equivalent_level pressures reference
exposure_level rm_acoustics_exposure_level pressures sample_rate reference
exposure_level_from_leq rm_acoustics_exposure_level_from_leq leq duration
exceedance_level rm_acoustics_exceedance_level levels percent
exponential_mean_squares rm_acoustics_exponential_mean_squares pressures sample_rate time_constant out
max_time_weighted_level rm_acoustics_max_time_weighted_level pressures sample_rate time_constant reference
peak_level rm_acoustics_peak_level pressures reference
daily_exposure_level rm_acoustics_daily_exposure_level levels durations reference_duration
noise_dose rm_acoustics_noise_dose levels durations criterion_level criterion_duration exchange_rate threshold
allowed_duration rm_acoustics_allowed_duration level criterion_level criterion_duration exchange_rate
dose_to_twa rm_acoustics_dose_to_twa dose criterion_level exchange_rate
mass_law_normal rm_acoustics_mass_law_normal surface_mass frequency impedance
mass_law_diffuse rm_acoustics_mass_law_diffuse surface_mass frequency impedance limit_angle
critical_frequency rm_acoustics_critical_frequency speed thickness young_modulus density poisson_ratio
absorption_area rm_acoustics_absorption_area areas coefficients
mean_absorption_coefficient rm_acoustics_mean_absorption_coefficient areas coefficients
sabine_reverberation_time rm_acoustics_sabine_reverberation_time volume absorption_area speed attenuation
eyring_reverberation_time rm_acoustics_eyring_reverberation_time volume surface_area mean_coefficient speed attenuation
sabine_absorption_area rm_acoustics_sabine_absorption_area volume reverberation_time speed attenuation
eyring_mean_coefficient rm_acoustics_eyring_mean_coefficient volume surface_area reverberation_time speed attenuation
millington_reverberation_time rm_acoustics_millington_reverberation_time volume areas coefficients speed attenuation
room_constant rm_acoustics_room_constant absorption_area mean_coefficient
critical_distance rm_acoustics_critical_distance directivity room_constant
direct_reverberant_level rm_acoustics_direct_reverberant_level power_level directivity distance room_constant
schroeder_frequency rm_acoustics_schroeder_frequency reverberation_time volume speed
rectangular_mode_frequency rm_acoustics_rectangular_mode_frequency lengths orders speed
mode_count rm_acoustics_mode_count volume area edge_length frequency speed
modal_density rm_acoustics_modal_density volume area edge_length frequency speed
mean_free_path rm_acoustics_mean_free_path volume area
fitzroy_reverberation_time rm_acoustics_fitzroy_reverberation_time volume areas coefficients speed
a_weighting rm_acoustics_a_weighting frequency
c_weighting rm_acoustics_c_weighting frequency
frequency_weighting rm_acoustics_frequency_weighting weighting frequency
weighting_filter rm_acoustics_weighting_filter weighting sample_rate sos
sos_response_db rm_acoustics_sos_response_db sos frequency sample_rate
sos_filter rm_acoustics_sos_filter sos state input out
weighted_band_levels rm_acoustics_weighted_band_levels weighting fraction first_index band_levels out
weighted_total_level rm_acoustics_weighted_total_level weighting fraction first_index band_levels
FUNCTIONS

for my $row (@functions) {
    for my $suffix ( q{}, '_f32' ) {
        my ( $name, $c_name, @args ) = @{$row};
        push @EXPORT_OK, $name . $suffix;
        Math::RiceMath::Acoustics::FFI::install( $name . $suffix, $c_name . $suffix, \@args );
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Acoustics - Sound levels, frequency bands, air properties and room acoustics

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Acoustics qw(db_sum speed_of_sound_air band_edges);
    printf "Combined level: %.3f dB\n", db_sum([60, 60]);
    printf "Dry-air speed: %.3f m/s\n", speed_of_sound_air(293.15);
    my $band = band_edges(3, 0);
    printf "Band centre: %.3f Hz\n", $band->{centre};

=head1 DESCRIPTION

Calculate sound levels, frequency bands, A/C/Z weightings, air properties, noise exposure, room reverberation, impulse-response metrics and wall sound loss. The module calls the verified Rust core through the C shared library C<ricemath-acoustics-capi> with L<FFI::Platypus>. It works with numbers and arrays. It does not read audio files.

Prebuilt C libraries are at L<https://github.com/ricemath/ricemath-acoustics/releases>.
Set C<RICEMATH_ACOUSTICS_LIB> to select a shared library.

=head1 INSTALLATION

Use Perl 5.20 or later and FFI::Platypus 2.00 or later. Install a prebuilt C shared library from L<https://github.com/ricemath/ricemath-acoustics/releases>. Set C<RICEMATH_ACOUSTICS_LIB> to its absolute path before loading the module. Then install the Perl module:

    cpanm Math::RiceMath::Acoustics

The Perl distribution does not build or install the C library. The loader can also find an installed shared library. In a repository checkout, it checks C<target/release/> last.

=head1 EXPORTS

Nothing is exported by default. Request names from C<@EXPORT_OK>:

    use Math::RiceMath::Acoustics qw(db_sum band_edges);

Each of the 63 functions has a C<_f32> twin with the same arguments. Each export has its own section below. The C<_f32> names use single precision. Each pair has the same arguments, domains, return structures and error classes.

=head1 FUNCTIONS

Arguments are positional. Array arguments are array references of numbers. All floating inputs must be finite unless a section states otherwise. Use SI units: K, Pa, m/s, Hz, seconds, metres, m^2, m^3, kg/m^2, kg/m^3, Pa s/m and radians. Attenuation is in inverse metres. Pressures and their reference must have the same units. Impulse responses start at the direct sound. Remove earlier samples first. Weighting codes are A=0, C=1, Z=2. Decay ranges are EarlyDecay=0, T20=1, T30=2. A fraction b means a 1/b-octave band with reference 1000 Hz. Only exact band frequencies are returned.

C<sos> contains rows C<[b0, b1, b2, a0, a1, a2]>. C<state> contains two-value rows, one per section. Preallocate output and scratch arrays as described below. Mutable arrays are copied back to the caller, including changes on error. Do not assume that an exception preserves output, scratch, SOS or state arrays.

Each function can throw C<InvalidInput> for a domain or buffer error and C<NoValue> when no finite result exists. Names here abbreviate the classes under C<Math::RiceMath::Acoustics::Error::>. See L</ERRORS> for all exceptions. Examples assume that you import the named function. Their numbers are inputs.

=head2 speed_of_sound_air

Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays. Return: Perl number. Speed of sound in metres per second (m/s). Call: C<speed_of_sound_air($temperature)>. Inputs: C<temperature> (K): Finite and greater than 0. Add 273.15 to a Celsius value. Errors follow L</ERRORS>. Example: C<< printf "%.3f m/s\n", speed_of_sound_air(293.15); >>

=head2 speed_of_sound_air_f32

Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays. Return: Perl number. Speed of sound in metres per second (m/s). Call: C<speed_of_sound_air_f32($temperature)>. Inputs: C<temperature> (K): Finite and greater than 0. Add 273.15 to a Celsius value. Errors follow L</ERRORS>. Example: C<< printf "%.3f m/s\n", speed_of_sound_air_f32(293.15); >>

=head2 air_density

Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models. Return: Perl number. Density in kilograms per cubic metre (kg/m^3). Call: C<air_density($temperature, $pressure)>. Inputs: C<temperature> (K): Finite and greater than 0. C<pressure> (Pa): Finite and greater than 0. Do not use gauge pressure. Errors follow L</ERRORS>. Example: C<< printf "%.4f kg/m3\n", air_density( 293.15, 101325 ); >>

=head2 air_density_f32

Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models. Return: Perl number. Density in kilograms per cubic metre (kg/m^3). Call: C<air_density_f32($temperature, $pressure)>. Inputs: C<temperature> (K): Finite and greater than 0. C<pressure> (Pa): Finite and greater than 0. Do not use gauge pressure. Errors follow L</ERRORS>. Example: C<< printf "%.4f kg/m3\n", air_density_f32( 293.15, 101325 ); >>

=head2 molar_mass_humid_air

Finds the molar mass of humid air. Return: Molar mass in kg/mol. Call: C<molar_mass_humid_air($vapour_fraction)>. Inputs: Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print molar_mass_humid_air(0.02), "\n"; >>

=head2 molar_mass_humid_air_f32

Finds the molar mass of humid air. Return: Molar mass in kg/mol. Call: C<molar_mass_humid_air_f32($vapour_fraction)>. Inputs: Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print molar_mass_humid_air_f32(0.02), "\n"; >>

=head2 heat_capacity_ratio_humid_air

Finds the heat capacity ratio of humid air. Return: Dimensionless heat capacity ratio. Call: C<heat_capacity_ratio_humid_air($vapour_fraction)>. Inputs: Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print heat_capacity_ratio_humid_air(0.02), "\n"; >>

=head2 heat_capacity_ratio_humid_air_f32

Finds the heat capacity ratio of humid air. Return: Dimensionless heat capacity ratio. Call: C<heat_capacity_ratio_humid_air_f32($vapour_fraction)>. Inputs: Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print heat_capacity_ratio_humid_air_f32(0.02), "\n"; >>

=head2 speed_of_sound_humid_air

Finds the sound speed of an ideal-gas mixture of air and water vapour. Return: Speed in m/s. Call: C<speed_of_sound_humid_air($temperature, $vapour_fraction)>. Inputs: Temperature is finite and positive (K). Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print speed_of_sound_humid_air(293.15, 0.02), "\n"; >>

=head2 speed_of_sound_humid_air_f32

Finds the sound speed of an ideal-gas mixture of air and water vapour. Return: Speed in m/s. Call: C<speed_of_sound_humid_air_f32($temperature, $vapour_fraction)>. Inputs: Temperature is finite and positive (K). Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print speed_of_sound_humid_air_f32(293.15, 0.02), "\n"; >>

=head2 humid_air_density

Finds the density of an ideal-gas mixture of air and water vapour. Return: Density in kg/m^3. Call: C<humid_air_density($temperature, $pressure, $vapour_fraction)>. Inputs: Temperature (K) and pressure (Pa) are finite and positive. Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print humid_air_density(293.15, 101325, 0.02), "\n"; >>

=head2 humid_air_density_f32

Finds the density of an ideal-gas mixture of air and water vapour. Return: Density in kg/m^3. Call: C<humid_air_density_f32($temperature, $pressure, $vapour_fraction)>. Inputs: Temperature (K) and pressure (Pa) are finite and positive. Vapour mole fraction is finite in [0, 1]. Errors follow L</ERRORS>. Example: C<< print humid_air_density_f32(293.15, 101325, 0.02), "\n"; >>

=head2 characteristic_impedance_air

Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device. Return: Perl number. Impedance in rayl (Pa s/m). Call: C<characteristic_impedance_air($temperature, $pressure)>. Inputs: C<temperature> (K): Finite and greater than 0. C<pressure> (Pa): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f Pa s/m\n", characteristic_impedance_air( 293.15, 101325 ); >>

=head2 characteristic_impedance_air_f32

Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device. Return: Perl number. Impedance in rayl (Pa s/m). Call: C<characteristic_impedance_air_f32($temperature, $pressure)>. Inputs: C<temperature> (K): Finite and greater than 0. C<pressure> (Pa): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f Pa s/m\n", characteristic_impedance_air_f32( 293.15, 101325 ); >>

=head2 wavelength

Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start. Return: Perl number. Wavelength in metres (m) when the inputs are in m/s and Hz. Call: C<wavelength($speed, $frequency)>. Inputs: C<speed> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.4f m\n", wavelength( 343, 1000 ); >>

=head2 wavelength_f32

Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start. Return: Perl number. Wavelength in metres (m) when the inputs are in m/s and Hz. Call: C<wavelength_f32($speed, $frequency)>. Inputs: C<speed> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.4f m\n", wavelength_f32( 343, 1000 ); >>

=head2 exact_centre_frequency

Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum. Return: Perl number. The exact centre frequency in Hz. Call: C<exact_centre_frequency($fraction, $index)>. Inputs: C<fraction> (none): 1 is an octave, 3 is a third octave. A whole number of 1 or more. C<index> (none): Any whole number. Band 0 is at or near 1000 Hz. Fraction fits unsigned 32-bit; index fits signed 32-bit. NoValue means a frequency is nonfinite or below the smallest normal value. Errors follow L</ERRORS>. Example: C<< printf "%.3f Hz\n", exact_centre_frequency( 3, 0 ); >>

=head2 exact_centre_frequency_f32

Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum. Return: Perl number. The exact centre frequency in Hz. Call: C<exact_centre_frequency_f32($fraction, $index)>. Inputs: C<fraction> (none): 1 is an octave, 3 is a third octave. A whole number of 1 or more. C<index> (none): Any whole number. Band 0 is at or near 1000 Hz. Fraction fits unsigned 32-bit; index fits signed 32-bit. NoValue means a frequency is nonfinite or below the smallest normal value. Errors follow L</ERRORS>. Example: C<< printf "%.3f Hz\n", exact_centre_frequency_f32( 3, 0 ); >>

=head2 band_edges

Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers. Return: A hash reference with the keys C<lower>, C<centre> and C<upper>. Each value is a number in Hz. Call: C<band_edges($fraction, $index)>. Inputs: C<fraction> (none): A whole number of 1 or more. C<index> (none): Any whole number. Fraction fits unsigned 32-bit; index fits signed 32-bit. NoValue means an edge or centre is nonfinite or below the smallest normal value. Errors follow L</ERRORS>. Example: C<< my $band = band_edges( 3, 0 ); printf "%.3f %.3f %.3f Hz\n", @{$band}{qw(lower centre upper)}; >>

=head2 band_edges_f32

Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers. Return: A hash reference with the keys C<lower>, C<centre> and C<upper>. Each value is a number in Hz. Call: C<band_edges_f32($fraction, $index)>. Inputs: C<fraction> (none): A whole number of 1 or more. C<index> (none): Any whole number. Fraction fits unsigned 32-bit; index fits signed 32-bit. NoValue means an edge or centre is nonfinite or below the smallest normal value. Errors follow L</ERRORS>. Example: C<< my $band = band_edges_f32( 3, 0 ); printf "%.3f %.3f %.3f Hz\n", @{$band}{qw(lower centre upper)}; >>

=head2 band_index

Tells you which band a frequency is in. You need it to sort measured frequencies into bands. Return: Perl number. The band number, a whole number. Call: C<band_index($fraction, $frequency)>. Inputs: C<fraction> (none): A whole number of 1 or more. C<frequency> (Hz): Finite and greater than 0. Fraction fits unsigned 32-bit. Bands include their lower edge. NoValue means an index or required edge cannot be represented. Errors follow L</ERRORS>. Example: C<< printf "%d\n", band_index( 3, 1000 ); >>

=head2 band_index_f32

Tells you which band a frequency is in. You need it to sort measured frequencies into bands. Return: Perl number. The band number, a whole number. Call: C<band_index_f32($fraction, $frequency)>. Inputs: C<fraction> (none): A whole number of 1 or more. C<frequency> (Hz): Finite and greater than 0. Fraction fits unsigned 32-bit. Bands include their lower edge. NoValue means an index or required edge cannot be represented. Errors follow L</ERRORS>. Example: C<< printf "%d\n", band_index_f32( 3, 1000 ); >>

=head2 band_filter

Builds a Butterworth band-pass filter for an exact fractional-octave band. Return: Integer section count; writes sos. Call: C<band_filter($fraction, $index, $order, $sample_rate, $sos)>. Inputs: Fraction is an unsigned 32-bit integer of at least 1. Index is signed 32-bit. Order is 1 to 4. Sample rate is finite and greater than twice the upper band edge. Preallocate order SOS rows. Errors follow L</ERRORS>. Example: C<< my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ]; band_filter(3, 0, 2, 48000, $sos); >>

=head2 band_filter_f32

Builds a Butterworth band-pass filter for an exact fractional-octave band. Return: Integer section count; writes sos. Call: C<band_filter_f32($fraction, $index, $order, $sample_rate, $sos)>. Inputs: Fraction is an unsigned 32-bit integer of at least 1. Index is signed 32-bit. Order is 1 to 4. Sample rate is finite and greater than twice the upper band edge. Preallocate order SOS rows. Errors follow L</ERRORS>. Example: C<< my $sos = [ map { [ (0) x 6 ] } 1 .. 2 ]; band_filter_f32(3, 0, 2, 48000, $sos); >>

=head2 clarity

Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80). Return: Perl number. The clarity in dB. Call: C<clarity($impulse, $sample_rate, $early_time)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<early_time> (seconds): Finite and greater than 0. Missing early or late energy gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.3f dB\n", clarity( $impulse, 1000, 0.05 ); >>

=head2 clarity_f32

Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80). Return: Perl number. The clarity_f32 in dB. Call: C<clarity_f32($impulse, $sample_rate, $early_time)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<early_time> (seconds): Finite and greater than 0. Missing early or late energy gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.3f dB\n", clarity_f32( $impulse, 1000, 0.05 ); >>

=head2 definition

Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50. Return: Perl number. A fraction from 0 to 1. It is not a percent. Call: C<definition($impulse, $sample_rate, $early_time)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<early_time> (seconds): Finite and greater than 0. All-zero impulse gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.4f\n", definition( $impulse, 1000, 0.05 ); >>

=head2 definition_f32

Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50. Return: Perl number. A fraction from 0 to 1. It is not a percent. Call: C<definition_f32($impulse, $sample_rate, $early_time)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<early_time> (seconds): Finite and greater than 0. All-zero impulse gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.4f\n", definition_f32( $impulse, 1000, 0.05 ); >>

=head2 centre_time

Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time. Return: Perl number. The centre time in seconds. Call: C<centre_time($impulse, $sample_rate)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. All-zero impulse gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.4f s\n", centre_time( $impulse, 1000 ); >>

=head2 centre_time_f32

Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time. Return: Perl number. The centre time in seconds. Call: C<centre_time_f32($impulse, $sample_rate)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. All-zero impulse gives NoValue. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; printf "%.4f s\n", centre_time_f32( $impulse, 1000 ); >>

=head2 db_from_power_ratio

Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier. Return: Perl number. The level in dB. Call: C<db_from_power_ratio($ratio)>. Inputs: C<ratio> (none): No unit. Finite and 0 or more. Zero ratio gives C<NoValue>. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_from_power_ratio(100); >>

=head2 db_from_power_ratio_f32

Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier. Return: Perl number. The level in dB. Call: C<db_from_power_ratio_f32($ratio)>. Inputs: C<ratio> (none): No unit. Finite and 0 or more. Zero ratio gives C<NoValue>. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_from_power_ratio_f32(100); >>

=head2 db_from_amplitude_ratio

Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level. Return: Perl number. The level in dB. Call: C<db_from_amplitude_ratio($ratio)>. Inputs: C<ratio> (none): No unit. Finite and 0 or more. Zero ratio gives C<NoValue>. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_from_amplitude_ratio(10); >>

=head2 db_from_amplitude_ratio_f32

Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level. Return: Perl number. The level in dB. Call: C<db_from_amplitude_ratio_f32($ratio)>. Inputs: C<ratio> (none): No unit. Finite and 0 or more. Zero ratio gives C<NoValue>. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_from_amplitude_ratio_f32(10); >>

=head2 power_ratio_from_db

Turns decibels back into a power ratio. You need it when you must work with real power values again. Return: Perl number. The power ratio, no unit. Call: C<power_ratio_from_db($level)>. Inputs: C<level> (dB): Finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f\n", power_ratio_from_db(30); >>

=head2 power_ratio_from_db_f32

Turns decibels back into a power ratio. You need it when you must work with real power values again. Return: Perl number. The power ratio, no unit. Call: C<power_ratio_from_db_f32($level)>. Inputs: C<level> (dB): Finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f\n", power_ratio_from_db_f32(30); >>

=head2 amplitude_ratio_from_db

Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level. Return: Perl number. The amplitude ratio, no unit. Call: C<amplitude_ratio_from_db($level)>. Inputs: C<level> (dB): Finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f\n", amplitude_ratio_from_db(40); >>

=head2 amplitude_ratio_from_db_f32

Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level. Return: Perl number. The amplitude ratio, no unit. Call: C<amplitude_ratio_from_db_f32($level)>. Inputs: C<level> (dB): Finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f\n", amplitude_ratio_from_db_f32(40); >>

=head2 db_sum

Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB. Return: Perl number. The total level in dB. Call: C<db_sum($levels)>. Inputs: C<levels> (dB): At least one value. Each value is finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_sum( [ 60, 60 ] ); >>

=head2 db_sum_f32

Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB. Return: Perl number. The total level in dB. Call: C<db_sum_f32($levels)>. Inputs: C<levels> (dB): At least one value. Each value is finite. A negative level is allowed. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_sum_f32( [ 60, 60 ] ); >>

=head2 db_mean

Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers. Return: Perl number. The mean level in dB. Call: C<db_mean($levels)>. Inputs: C<levels> (dB): At least one value. Each value is finite. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_mean( [ 60, 70 ] ); >>

=head2 db_mean_f32

Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers. Return: Perl number. The mean level in dB. Call: C<db_mean_f32($levels)>. Inputs: C<levels> (dB): At least one value. Each value is finite. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_mean_f32( [ 60, 70 ] ); >>

=head2 db_difference

Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement. Return: Perl number. The level of the source alone, in dB. Call: C<db_difference($total, $background)>. Inputs: C<total> (dB): Finite. C<background> (dB): Finite. It must be lower than C<total>. A total at or below background gives InvalidInput. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_difference( 70, 60 ); >>

=head2 db_difference_f32

Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement. Return: Perl number. The level of the source alone, in dB. Call: C<db_difference_f32($total, $background)>. Inputs: C<total> (dB): Finite. C<background> (dB): Finite. It must be lower than C<total>. A total at or below background gives InvalidInput. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", db_difference_f32( 70, 60 ); >>

=head2 schroeder_decay

Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room. Return: The call returns C<undef>. It writes the curve (dB) into the array that C<out> refers to. The curve starts at 0 dB and does not rise. Call: C<schroeder_decay($impulse, $out)>. Inputs: C<impulse> (none): At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. C<out> (none): It must be as long as C<impulse> or longer. All-zero impulse gives NoValue. A tail of zeros writes negative infinity to the corresponding decay entries. Errors follow L</ERRORS>. Example: C<< my @out = (0) x 4; schroeder_decay( [ 1, 0.5, 0.25, 0.125 ], \@out ); printf "%.3f\n", $_ for @out; >>

=head2 schroeder_decay_f32

Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room. Return: The call returns C<undef>. It writes the curve (dB) into the array that C<out> refers to. The curve starts at 0 dB and does not rise. Call: C<schroeder_decay_f32($impulse, $out)>. Inputs: C<impulse> (none): At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound. C<out> (none): It must be as long as C<impulse> or longer. All-zero impulse gives NoValue. A tail of zeros writes negative infinity to the corresponding decay entries. Errors follow L</ERRORS>. Example: C<< my @out = (0) x 4; schroeder_decay_f32( [ 1, 0.5, 0.25, 0.125 ], \@out ); printf "%.3f\n", $_ for @out; >>

=head2 decay_time

Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30. Return: Perl number. The reverberation time in seconds. Call: C<decay_time($impulse, $sample_rate, $range, $scratch)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<range> (none): 0, 1 or 2. C<scratch> (none): It must be as long as C<impulse> or longer. The time extrapolates the fitted slope to a 60 dB drop. NoValue means all-zero impulse, an unreached end level, fewer than two fit samples, or a nonnegative slope. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; my @scratch = (0) x 1000; printf "%.4f s\n", decay_time( $impulse, 1000, 1, \@scratch ); >>

=head2 decay_time_f32

Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30. Return: Perl number. The reverberation time in seconds. Call: C<decay_time_f32($impulse, $sample_rate, $range, $scratch)>. Inputs: C<impulse> (none): At least one value. Each value is finite. The first sample is the direct sound. C<sample_rate> (Hz): Finite and greater than 0. C<range> (none): 0, 1 or 2. C<scratch> (none): It must be as long as C<impulse> or longer. The time extrapolates the fitted slope to a 60 dB drop. NoValue means all-zero impulse, an unreached end level, fewer than two fit samples, or a nonnegative slope. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; my @scratch = (0) x 1000; printf "%.4f s\n", decay_time_f32( $impulse, 1000, 1, \@scratch ); >>

=head2 decay_time_between

Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit. Return: Perl number. The reverberation time in seconds. Call: C<decay_time_between($impulse, $sample_rate, $start_db, $end_db, $scratch)>. Inputs: C<impulse> (none): At least one value. Each value is finite. C<sample_rate> (Hz): Finite and greater than 0. C<start_db> (dB): Finite and 0 or less. C<end_db> (dB): Finite and lower than C<start_db>. C<scratch> (none): It must be as long as C<impulse> or longer. The time extrapolates the fitted slope to a 60 dB drop. NoValue means all-zero impulse, an unreached end level, fewer than two fit samples, or a nonnegative slope. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; my @scratch = (0) x 1000; printf "%.4f s\n", decay_time_between( $impulse, 1000, -5, -25, \@scratch ); >>

=head2 decay_time_between_f32

Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit. Return: Perl number. The reverberation time in seconds. Call: C<decay_time_between_f32($impulse, $sample_rate, $start_db, $end_db, $scratch)>. Inputs: C<impulse> (none): At least one value. Each value is finite. C<sample_rate> (Hz): Finite and greater than 0. C<start_db> (dB): Finite and 0 or less. C<end_db> (dB): Finite and lower than C<start_db>. C<scratch> (none): It must be as long as C<impulse> or longer. The time extrapolates the fitted slope to a 60 dB drop. NoValue means all-zero impulse, an unreached end level, fewer than two fit samples, or a nonnegative slope. Errors follow L</ERRORS>. Example: C<< my $impulse = [ map { exp( -$_ / 100 ) } 0 .. 999 ]; my @scratch = (0) x 1000; printf "%.4f s\n", decay_time_between_f32( $impulse, 1000, -5, -25, \@scratch ); >>

=head2 equivalent_level

Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour. Return: Perl number. The level (Leq) in dB. Call: C<equivalent_level($pressures, $reference)>. Inputs: C<pressures> (for example Pa): At least one value. Each value is finite. A negative sample is allowed. C<reference> (none): Finite and greater than 0. All-zero pressures give NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", equivalent_level( [ 0.1, -0.1, 0.1, -0.1 ], 0.00002 ); >>

=head2 equivalent_level_f32

Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour. Return: Perl number. The level (Leq) in dB. Call: C<equivalent_level_f32($pressures, $reference)>. Inputs: C<pressures> (for example Pa): At least one value. Each value is finite. A negative sample is allowed. C<reference> (none): Finite and greater than 0. All-zero pressures give NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", equivalent_level_f32( [ 0.1, -0.1, 0.1, -0.1 ], 0.00002 ); >>

=head2 exposure_level

Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one. Return: Perl number. The sound exposure level (SEL) in dB. Call: C<exposure_level($pressures, $sample_rate, $reference)>. Inputs: C<pressures> (for example Pa): At least one value. Each value is finite. C<sample_rate> (Hz): Finite and greater than 0. C<reference> (none): Finite and greater than 0. All-zero pressures give NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", exposure_level( [ 0.1, -0.1, 0.1, -0.1 ], 4, 0.00002 ); >>

=head2 exposure_level_f32

Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one. Return: Perl number. The sound exposure level (SEL) in dB. Call: C<exposure_level_f32($pressures, $sample_rate, $reference)>. Inputs: C<pressures> (for example Pa): At least one value. Each value is finite. C<sample_rate> (Hz): Finite and greater than 0. C<reference> (none): Finite and greater than 0. All-zero pressures give NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", exposure_level_f32( [ 0.1, -0.1, 0.1, -0.1 ], 4, 0.00002 ); >>

=head2 exposure_level_from_leq

Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples. Return: Perl number. The sound exposure level in dB. Call: C<exposure_level_from_leq($leq, $duration)>. Inputs: C<leq> (dB): Finite. C<duration> (seconds): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", exposure_level_from_leq( 70, 3600 ); >>

=head2 exposure_level_from_leq_f32

Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples. Return: Perl number. The sound exposure level in dB. Call: C<exposure_level_from_leq_f32($leq, $duration)>. Inputs: C<leq> (dB): Finite. C<duration> (seconds): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", exposure_level_from_leq_f32( 70, 3600 ); >>

=head2 exceedance_level

Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise. Return: Perl number. The level in dB. Call: C<exceedance_level($levels, $percent)>. Inputs: C<levels> (dB): At least one value. Each value is finite. The function sorts this list in place, largest first. C<percent> (percent): Finite and from 0 to 100, inclusive. Give 10 for 10 percent, not 0.1. Errors follow L</ERRORS>. Example: C<< my @levels = ( 50, 60, 70, 80 ); printf "%.3f dB\n", exceedance_level( \@levels, 10 ); >>

=head2 exceedance_level_f32

Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise. Return: Perl number. The level in dB. Call: C<exceedance_level_f32($levels, $percent)>. Inputs: C<levels> (dB): At least one value. Each value is finite. The function sorts this list in place, largest first. C<percent> (percent): Finite and from 0 to 100, inclusive. Give 10 for 10 percent, not 0.1. Errors follow L</ERRORS>. Example: C<< my @levels = ( 50, 60, 70, 80 ); printf "%.3f dB\n", exceedance_level_f32( \@levels, 10 ); >>

=head2 exponential_mean_squares

Averages squared pressures with an exponential time weighting, starting at zero. Return: undef; writes mean-square pressures to out. Call: C<exponential_mean_squares($pressures, $sample_rate, $time_constant, $out)>. Inputs: Pressures are nonempty and finite. Sample rate and time constant are finite and positive. Out is at least as long as pressures. Fast uses 0.125 s; Slow uses 1 s. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; exponential_mean_squares([0.1, 0.2], 48000, 0.125, $out); >>

=head2 exponential_mean_squares_f32

Averages squared pressures with an exponential time weighting, starting at zero. Return: undef; writes mean-square pressures to out. Call: C<exponential_mean_squares_f32($pressures, $sample_rate, $time_constant, $out)>. Inputs: Pressures are nonempty and finite. Sample rate and time constant are finite and positive. Out is at least as long as pressures. Fast uses 0.125 s; Slow uses 1 s. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; exponential_mean_squares_f32([0.1, 0.2], 48000, 0.125, $out); >>

=head2 max_time_weighted_level

Finds the maximum exponentially averaged pressure level. Return: Level in dB relative to reference. Call: C<max_time_weighted_level($pressures, $sample_rate, $time_constant, $reference)>. Inputs: Pressures are nonempty and finite. Sample rate, time constant and reference are finite and positive. Zero maximum mean square gives NoValue. Errors follow L</ERRORS>. Example: C<< print max_time_weighted_level([0.1, 0.2], 48000, 0.125, 0.00002), "\n"; >>

=head2 max_time_weighted_level_f32

Finds the maximum exponentially averaged pressure level. Return: Level in dB relative to reference. Call: C<max_time_weighted_level_f32($pressures, $sample_rate, $time_constant, $reference)>. Inputs: Pressures are nonempty and finite. Sample rate, time constant and reference are finite and positive. Zero maximum mean square gives NoValue. Errors follow L</ERRORS>. Example: C<< print max_time_weighted_level_f32([0.1, 0.2], 48000, 0.125, 0.00002), "\n"; >>

=head2 peak_level

Finds the level of the largest absolute pressure. Return: Peak level in dB relative to reference. Call: C<peak_level($pressures, $reference)>. Inputs: Pressures are nonempty and finite. Reference is finite and positive. Zero peak pressure gives NoValue. Errors follow L</ERRORS>. Example: C<< print peak_level([0.1, -0.2], 0.00002), "\n"; >>

=head2 peak_level_f32

Finds the level of the largest absolute pressure. Return: Peak level in dB relative to reference. Call: C<peak_level_f32($pressures, $reference)>. Inputs: Pressures are nonempty and finite. Reference is finite and positive. Zero peak pressure gives NoValue. Errors follow L</ERRORS>. Example: C<< print peak_level_f32([0.1, -0.2], 0.00002), "\n"; >>

=head2 daily_exposure_level

Finds an energy-equivalent daily exposure level. Return: Level in dB. Call: C<daily_exposure_level($levels, $durations, $reference_duration)>. Inputs: Levels are nonempty and finite. Durations have the same length and are finite and nonnegative. Reference duration is finite and positive. All-zero durations give NoValue. Errors follow L</ERRORS>. Example: C<< print daily_exposure_level([80, 85], [3600, 3600], 28800), "\n"; >>

=head2 daily_exposure_level_f32

Finds an energy-equivalent daily exposure level. Return: Level in dB. Call: C<daily_exposure_level_f32($levels, $durations, $reference_duration)>. Inputs: Levels are nonempty and finite. Durations have the same length and are finite and nonnegative. Reference duration is finite and positive. All-zero durations give NoValue. Errors follow L</ERRORS>. Example: C<< print daily_exposure_level_f32([80, 85], [3600, 3600], 28800), "\n"; >>

=head2 noise_dose

Finds noise dose from exposure durations and an exchange rate. Return: Dose in percent. Call: C<noise_dose($levels, $durations, $criterion_level, $criterion_duration, $exchange_rate, $threshold)>. Inputs: Levels are nonempty and finite. Durations have equal length and are finite and nonnegative. Criterion level and threshold are finite dB levels. Criterion duration and exchange rate are finite and positive. No selected exposure gives NoValue. Threshold is a required number. Errors follow L</ERRORS>. Example: C<< print noise_dose([85], [28800], 85, 28800, 3, 80), "\n"; >>

=head2 noise_dose_f32

Finds noise dose from exposure durations and an exchange rate. Return: Dose in percent. Call: C<noise_dose_f32($levels, $durations, $criterion_level, $criterion_duration, $exchange_rate, $threshold)>. Inputs: Levels are nonempty and finite. Durations have equal length and are finite and nonnegative. Criterion level and threshold are finite dB levels. Criterion duration and exchange rate are finite and positive. No selected exposure gives NoValue. Threshold is a required number. Errors follow L</ERRORS>. Example: C<< print noise_dose_f32([85], [28800], 85, 28800, 3, 80), "\n"; >>

=head2 allowed_duration

Finds the allowed exposure duration at a level. Return: Duration in seconds. Call: C<allowed_duration($level, $criterion_level, $criterion_duration, $exchange_rate)>. Inputs: Level and criterion level are finite. Criterion duration and exchange rate are finite and positive. Errors follow L</ERRORS>. Example: C<< print allowed_duration(88, 85, 28800, 3), "\n"; >>

=head2 allowed_duration_f32

Finds the allowed exposure duration at a level. Return: Duration in seconds. Call: C<allowed_duration_f32($level, $criterion_level, $criterion_duration, $exchange_rate)>. Inputs: Level and criterion level are finite. Criterion duration and exchange rate are finite and positive. Errors follow L</ERRORS>. Example: C<< print allowed_duration_f32(88, 85, 28800, 3), "\n"; >>

=head2 dose_to_twa

Converts a noise dose to a time-weighted average level. Return: Level in dB. Call: C<dose_to_twa($dose, $criterion_level, $exchange_rate)>. Inputs: Dose is finite and nonnegative (percent). Criterion level is finite. Exchange rate is finite and positive. Zero dose gives NoValue. Errors follow L</ERRORS>. Example: C<< print dose_to_twa(100, 85, 3), "\n"; >>

=head2 dose_to_twa_f32

Converts a noise dose to a time-weighted average level. Return: Level in dB. Call: C<dose_to_twa_f32($dose, $criterion_level, $exchange_rate)>. Inputs: Dose is finite and nonnegative (percent). Criterion level is finite. Exchange rate is finite and positive. Zero dose gives NoValue. Errors follow L</ERRORS>. Example: C<< print dose_to_twa_f32(100, 85, 3), "\n"; >>

=head2 mass_law_normal

Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number. Return: Perl number. Transmission loss in dB. Call: C<mass_law_normal($surface_mass, $frequency, $impedance)>. Inputs: C<surface_mass> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. C<impedance> (none): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", mass_law_normal( 10, 1000, 413.3 ); >>

=head2 mass_law_normal_f32

Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number. Return: Perl number. Transmission loss in dB. Call: C<mass_law_normal_f32($surface_mass, $frequency, $impedance)>. Inputs: C<surface_mass> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. C<impedance> (none): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", mass_law_normal_f32( 10, 1000, 413.3 ); >>

=head2 mass_law_diffuse

Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. Return: Perl number. Transmission loss in dB. Call: C<mass_law_diffuse($surface_mass, $frequency, $impedance, $limit_angle)>. Inputs: C<surface_mass> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. C<impedance> (none): Finite and greater than 0. C<limit_angle> (not degrees): Finite, greater than 0 and at most pi/2. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", mass_law_diffuse( 10, 1000, 413.3, 1.3 ); >>

=head2 mass_law_diffuse_f32

Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room. Return: Perl number. Transmission loss in dB. Call: C<mass_law_diffuse_f32($surface_mass, $frequency, $impedance, $limit_angle)>. Inputs: C<surface_mass> (none): Finite and greater than 0. C<frequency> (Hz): Finite and greater than 0. C<impedance> (none): Finite and greater than 0. C<limit_angle> (not degrees): Finite, greater than 0 and at most pi/2. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", mass_law_diffuse_f32( 10, 1000, 413.3, 1.3 ); >>

=head2 critical_frequency

Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall. Return: Perl number. The critical frequency in Hz. Call: C<critical_frequency($speed, $thickness, $young_modulus, $density, $poisson_ratio)>. Inputs: C<speed> (none): Finite and greater than 0. C<thickness> (not millimetres): Finite and greater than 0. C<young_modulus> (Pa): Finite and greater than 0. C<density> (none): Finite and greater than 0. C<poisson_ratio> (none): No unit. Finite, from 0 up to but not including 1. Errors follow L</ERRORS>. Example: C<< printf "%.1f Hz\n", critical_frequency( 343, 0.01, 70e9, 2500, 0.22 ); >>

=head2 critical_frequency_f32

Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall. Return: Perl number. The critical frequency in Hz. Call: C<critical_frequency_f32($speed, $thickness, $young_modulus, $density, $poisson_ratio)>. Inputs: C<speed> (none): Finite and greater than 0. C<thickness> (not millimetres): Finite and greater than 0. C<young_modulus> (Pa): Finite and greater than 0. C<density> (none): Finite and greater than 0. C<poisson_ratio> (none): No unit. Finite, from 0 up to but not including 1. Errors follow L</ERRORS>. Example: C<< printf "%.1f Hz\n", critical_frequency_f32( 343, 0.01, 70e9, 2500, 0.22 ); >>

=head2 absorption_area

Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time. Return: Perl number. The absorption area in the same unit as the areas (for example m^2). Call: C<absorption_area($areas, $coefficients)>. Inputs: C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): The list has the same length as C<areas>. Each value is finite and from 0 to 1. Do not use percent. Errors follow L</ERRORS>. Example: C<< printf "%.3f m2\n", absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] ); >>

=head2 absorption_area_f32

Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time. Return: Perl number. The absorption area in the same unit as the areas (for example m^2). Call: C<absorption_area_f32($areas, $coefficients)>. Inputs: C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): The list has the same length as C<areas>. Each value is finite and from 0 to 1. Do not use percent. Errors follow L</ERRORS>. Example: C<< printf "%.3f m2\n", absorption_area_f32( [ 10, 20 ], [ 0.2, 0.5 ] ); >>

=head2 mean_absorption_coefficient

Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time. Return: Perl number. The mean coefficient, from 0 to 1, no unit. Call: C<mean_absorption_coefficient($areas, $coefficients)>. Inputs: C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): Same length as C<areas>. Each value is finite and from 0 to 1. Zero total surface area gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.4f\n", mean_absorption_coefficient( [ 10, 20 ], [ 0.2, 0.5 ] ); >>

=head2 mean_absorption_coefficient_f32

Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time. Return: Perl number. The mean coefficient, from 0 to 1, no unit. Call: C<mean_absorption_coefficient_f32($areas, $coefficients)>. Inputs: C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): Same length as C<areas>. Each value is finite and from 0 to 1. Zero total surface area gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.4f\n", mean_absorption_coefficient_f32( [ 10, 20 ], [ 0.2, 0.5 ] ); >>

=head2 sabine_reverberation_time

Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption. Return: Perl number. Reverberation time in seconds. Call: C<sabine_reverberation_time($volume, $absorption_area, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<absorption_area> (none): Finite and 0 or more. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", sabine_reverberation_time( 200, 20, 343, 0 ); >>

=head2 sabine_reverberation_time_f32

Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption. Return: Perl number. Reverberation time in seconds. Call: C<sabine_reverberation_time_f32($volume, $absorption_area, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<absorption_area> (none): Finite and 0 or more. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", sabine_reverberation_time_f32( 200, 20, 343, 0 ); >>

=head2 eyring_reverberation_time

Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption. Return: Perl number. Reverberation time in seconds. A coefficient of 1 gives 0. Call: C<eyring_reverberation_time($volume, $surface_area, $mean_coefficient, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<surface_area> (none): Finite and greater than 0. C<mean_coefficient> (none): Finite and from 0 to 1. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", eyring_reverberation_time( 200, 220, 0.1, 343, 0 ); >>

=head2 eyring_reverberation_time_f32

Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption. Return: Perl number. Reverberation time in seconds. A coefficient of 1 gives 0. Call: C<eyring_reverberation_time_f32($volume, $surface_area, $mean_coefficient, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<surface_area> (none): Finite and greater than 0. C<mean_coefficient> (none): Finite and from 0 to 1. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", eyring_reverberation_time_f32( 200, 220, 0.1, 343, 0 ); >>

=head2 sabine_absorption_area

Finds the Sabine absorption area for a target reverberation time. Return: Area in m^2. Call: C<sabine_absorption_area($volume, $reverberation_time, $speed, $attenuation)>. Inputs: Volume, reverberation time and speed are finite and positive. Attenuation is finite and nonnegative. A target that needs negative absorption gives NoValue. Errors follow L</ERRORS>. Example: C<< print sabine_absorption_area(100, 0.5, 343, 0), "\n"; >>

=head2 sabine_absorption_area_f32

Finds the Sabine absorption area for a target reverberation time. Return: Area in m^2. Call: C<sabine_absorption_area_f32($volume, $reverberation_time, $speed, $attenuation)>. Inputs: Volume, reverberation time and speed are finite and positive. Attenuation is finite and nonnegative. A target that needs negative absorption gives NoValue. Errors follow L</ERRORS>. Example: C<< print sabine_absorption_area_f32(100, 0.5, 343, 0), "\n"; >>

=head2 eyring_mean_coefficient

Finds the Eyring mean absorption coefficient for a target time. Return: Dimensionless mean coefficient. Call: C<eyring_mean_coefficient($volume, $surface_area, $reverberation_time, $speed, $attenuation)>. Inputs: Volume, surface area, reverberation time and speed are finite and positive. Attenuation is finite and nonnegative. A target that needs negative absorption gives NoValue. Errors follow L</ERRORS>. Example: C<< print eyring_mean_coefficient(100, 150, 0.5, 343, 0), "\n"; >>

=head2 eyring_mean_coefficient_f32

Finds the Eyring mean absorption coefficient for a target time. Return: Dimensionless mean coefficient. Call: C<eyring_mean_coefficient_f32($volume, $surface_area, $reverberation_time, $speed, $attenuation)>. Inputs: Volume, surface area, reverberation time and speed are finite and positive. Attenuation is finite and nonnegative. A target that needs negative absorption gives NoValue. Errors follow L</ERRORS>. Example: C<< print eyring_mean_coefficient_f32(100, 150, 0.5, 343, 0), "\n"; >>

=head2 millington_reverberation_time

Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different. Return: Perl number. Reverberation time in seconds. Call: C<millington_reverberation_time($volume, $areas, $coefficients, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): Same length as C<areas>. Each value is finite and from 0 to 1. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", millington_reverberation_time( 200, [ 100, 120 ], [ 0.1, 0.2 ], 343, 0 ); >>

=head2 millington_reverberation_time_f32

Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different. Return: Perl number. Reverberation time in seconds. Call: C<millington_reverberation_time_f32($volume, $areas, $coefficients, $speed, $attenuation)>. Inputs: C<volume> (none): Finite and greater than 0. C<areas> (none): At least one value. Each value is finite and 0 or more. C<coefficients> (none): Same length as C<areas>. Each value is finite and from 0 to 1. C<speed> (none): Finite and greater than 0. C<attenuation> (none): Finite and 0 or more. Give 0 to ignore the air. Zero total absorption, including the air term, gives NoValue. Errors follow L</ERRORS>. Example: C<< printf "%.3f s\n", millington_reverberation_time_f32( 200, [ 100, 120 ], [ 0.1, 0.2 ], 343, 0 ); >>

=head2 room_constant

Finds the room constant from absorption area and mean coefficient. Return: Room constant in m^2. Call: C<room_constant($absorption_area, $mean_coefficient)>. Inputs: Absorption area is finite and positive. Mean coefficient is finite in [0, 1). Errors follow L</ERRORS>. Example: C<< print room_constant(20, 0.2), "\n"; >>

=head2 room_constant_f32

Finds the room constant from absorption area and mean coefficient. Return: Room constant in m^2. Call: C<room_constant_f32($absorption_area, $mean_coefficient)>. Inputs: Absorption area is finite and positive. Mean coefficient is finite in [0, 1). Errors follow L</ERRORS>. Example: C<< print room_constant_f32(20, 0.2), "\n"; >>

=head2 critical_distance

Finds the distance where direct and reverberant sound energies are equal. Return: Distance in metres. Call: C<critical_distance($directivity, $room_constant)>. Inputs: Directivity and room constant are finite and positive. Errors follow L</ERRORS>. Example: C<< print critical_distance(1, 25), "\n"; >>

=head2 critical_distance_f32

Finds the distance where direct and reverberant sound energies are equal. Return: Distance in metres. Call: C<critical_distance_f32($directivity, $room_constant)>. Inputs: Directivity and room constant are finite and positive. Errors follow L</ERRORS>. Example: C<< print critical_distance_f32(1, 25), "\n"; >>

=head2 direct_reverberant_level

Combines direct and reverberant sound from a sound power level. Return: Pressure level in dB. Call: C<direct_reverberant_level($power_level, $directivity, $distance, $room_constant)>. Inputs: Power level, directivity, distance and room constant are finite and positive. Errors follow L</ERRORS>. Example: C<< print direct_reverberant_level(80, 1, 2, 25), "\n"; >>

=head2 direct_reverberant_level_f32

Combines direct and reverberant sound from a sound power level. Return: Pressure level in dB. Call: C<direct_reverberant_level_f32($power_level, $directivity, $distance, $room_constant)>. Inputs: Power level, directivity, distance and room constant are finite and positive. Errors follow L</ERRORS>. Example: C<< print direct_reverberant_level_f32(80, 1, 2, 25), "\n"; >>

=head2 schroeder_frequency

Estimates the transition frequency for a room. Return: Frequency in Hz. Call: C<schroeder_frequency($reverberation_time, $volume, $speed)>. Inputs: Reverberation time, volume and speed are finite and positive. Errors follow L</ERRORS>. Example: C<< print schroeder_frequency(0.5, 100, 343), "\n"; >>

=head2 schroeder_frequency_f32

Estimates the transition frequency for a room. Return: Frequency in Hz. Call: C<schroeder_frequency_f32($reverberation_time, $volume, $speed)>. Inputs: Reverberation time, volume and speed are finite and positive. Errors follow L</ERRORS>. Example: C<< print schroeder_frequency_f32(0.5, 100, 343), "\n"; >>

=head2 rectangular_mode_frequency

Finds the frequency of a rectangular-room mode. Return: Frequency in Hz. Call: C<rectangular_mode_frequency($lengths, $orders, $speed)>. Inputs: Lengths and orders each hold three values. Lengths and speed are finite and positive. Orders are unsigned 32-bit integers. All-zero orders give NoValue. Errors follow L</ERRORS>. Example: C<< print rectangular_mode_frequency([5, 4, 3], [1, 0, 0], 343), "\n"; >>

=head2 rectangular_mode_frequency_f32

Finds the frequency of a rectangular-room mode. Return: Frequency in Hz. Call: C<rectangular_mode_frequency_f32($lengths, $orders, $speed)>. Inputs: Lengths and orders each hold three values. Lengths and speed are finite and positive. Orders are unsigned 32-bit integers. All-zero orders give NoValue. Errors follow L</ERRORS>. Example: C<< print rectangular_mode_frequency_f32([5, 4, 3], [1, 0, 0], 343), "\n"; >>

=head2 mode_count

Estimates the number of modes up to a frequency with the Weyl relation. Return: Mode count as a Perl number. Call: C<mode_count($volume, $area, $edge_length, $frequency, $speed)>. Inputs: Volume, area, total edge length and speed are finite and positive. Frequency is finite and nonnegative. Errors follow L</ERRORS>. Example: C<< print mode_count(60, 94, 48, 500, 343), "\n"; >>

=head2 mode_count_f32

Estimates the number of modes up to a frequency with the Weyl relation. Return: Mode count as a Perl number. Call: C<mode_count_f32($volume, $area, $edge_length, $frequency, $speed)>. Inputs: Volume, area, total edge length and speed are finite and positive. Frequency is finite and nonnegative. Errors follow L</ERRORS>. Example: C<< print mode_count_f32(60, 94, 48, 500, 343), "\n"; >>

=head2 modal_density

Estimates the number of modes per unit frequency. Return: Modes per Hz as a Perl number. Call: C<modal_density($volume, $area, $edge_length, $frequency, $speed)>. Inputs: Volume, area, total edge length and speed are finite and positive. Frequency is finite and nonnegative. Errors follow L</ERRORS>. Example: C<< print modal_density(60, 94, 48, 500, 343), "\n"; >>

=head2 modal_density_f32

Estimates the number of modes per unit frequency. Return: Modes per Hz as a Perl number. Call: C<modal_density_f32($volume, $area, $edge_length, $frequency, $speed)>. Inputs: Volume, area, total edge length and speed are finite and positive. Frequency is finite and nonnegative. Errors follow L</ERRORS>. Example: C<< print modal_density_f32(60, 94, 48, 500, 343), "\n"; >>

=head2 mean_free_path

Finds the mean distance between surface reflections. Return: Length in metres. Call: C<mean_free_path($volume, $area)>. Inputs: Volume and area are finite and positive. Errors follow L</ERRORS>. Example: C<< print mean_free_path(60, 94), "\n"; >>

=head2 mean_free_path_f32

Finds the mean distance between surface reflections. Return: Length in metres. Call: C<mean_free_path_f32($volume, $area)>. Inputs: Volume and area are finite and positive. Errors follow L</ERRORS>. Example: C<< print mean_free_path_f32(60, 94), "\n"; >>

=head2 fitzroy_reverberation_time

Estimates reverberation time for absorption that differs by room axis. Return: Time in seconds. Call: C<fitzroy_reverberation_time($volume, $areas, $coefficients, $speed)>. Inputs: Volume and speed are finite and positive. Areas and coefficients each have three values, one per axis. Areas are finite and positive. Coefficients are finite in (0, 1]. Each area is the combined area of the two walls normal to one axis. A coefficient of 1 contributes zero to the time. Errors follow L</ERRORS>. Example: C<< print fitzroy_reverberation_time(60, [24, 30, 40], [0.2, 0.3, 0.4], 343), "\n"; >>

=head2 fitzroy_reverberation_time_f32

Estimates reverberation time for absorption that differs by room axis. Return: Time in seconds. Call: C<fitzroy_reverberation_time_f32($volume, $areas, $coefficients, $speed)>. Inputs: Volume and speed are finite and positive. Areas and coefficients each have three values, one per axis. Areas are finite and positive. Coefficients are finite in (0, 1]. Each area is the combined area of the two walls normal to one axis. A coefficient of 1 contributes zero to the time. Errors follow L</ERRORS>. Example: C<< print fitzroy_reverberation_time_f32(60, [24, 30, 40], [0.2, 0.3, 0.4], 343), "\n"; >>

=head2 a_weighting

Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street. Return: Perl number. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. Call: C<a_weighting($frequency)>. Inputs: C<frequency> (not radians for each second): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", a_weighting(100); >>

=head2 a_weighting_f32

Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street. Return: Perl number. The A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. Call: C<a_weighting_f32($frequency)>. Inputs: C<frequency> (not radians for each second): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", a_weighting_f32(100); >>

=head2 c_weighting

Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise. Return: Perl number. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. Call: C<c_weighting($frequency)>. Inputs: C<frequency> (not radians for each second): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", c_weighting(100); >>

=head2 c_weighting_f32

Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise. Return: Perl number. The C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0. Call: C<c_weighting_f32($frequency)>. Inputs: C<frequency> (not radians for each second): Finite and greater than 0. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", c_weighting_f32(100); >>

=head2 frequency_weighting

Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings. Return: Perl number. The correction in dB. For Z it is exactly 0. Call: C<frequency_weighting($weighting, $frequency)>. Inputs: C<weighting> (none): 0, 1 or 2. C<frequency> (Hz): Finite and greater than 0. This is also true for Z. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", frequency_weighting( 0, 100 ); >>

=head2 frequency_weighting_f32

Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings. Return: Perl number. The correction in dB. For Z it is exactly 0. Call: C<frequency_weighting_f32($weighting, $frequency)>. Inputs: C<weighting> (none): 0, 1 or 2. C<frequency> (Hz): Finite and greater than 0. This is also true for Z. Errors follow L</ERRORS>. Example: C<< printf "%.3f dB\n", frequency_weighting_f32( 0, 100 ); >>

=head2 weighting_filter

Builds a digital A, C or Z frequency-weighting filter. Return: Integer section count; writes sos. Call: C<weighting_filter($weighting, $sample_rate, $sos)>. Inputs: Weighting is 0, 1 or 2. Sample rate is finite and positive. A and C require sample rate greater than 2000 Hz. SOS needs three rows for A, two for C and none for Z. Errors follow L</ERRORS>. Example: C<< my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ]; weighting_filter(0, 48000, $sos); >>

=head2 weighting_filter_f32

Builds a digital A, C or Z frequency-weighting filter. Return: Integer section count; writes sos. Call: C<weighting_filter_f32($weighting, $sample_rate, $sos)>. Inputs: Weighting is 0, 1 or 2. Sample rate is finite and positive. A and C require sample rate greater than 2000 Hz. SOS needs three rows for A, two for C and none for Z. Errors follow L</ERRORS>. Example: C<< my $sos = [ map { [ (0) x 6 ] } 1 .. 3 ]; weighting_filter_f32(0, 48000, $sos); >>

=head2 sos_response_db

Finds the magnitude response of a series of second-order sections. Return: Response in dB. Call: C<sos_response_db($sos, $frequency, $sample_rate)>. Inputs: SOS coefficients are finite and a0 is 1. Sample rate is finite and positive. Frequency is finite, positive and below half the sample rate. Zero response gives NoValue. Errors follow L</ERRORS>. Example: C<< print sos_response_db([[1, 0, 0, 1, 0, 0]], 1000, 48000), "\n"; >>

=head2 sos_response_db_f32

Finds the magnitude response of a series of second-order sections. Return: Response in dB. Call: C<sos_response_db_f32($sos, $frequency, $sample_rate)>. Inputs: SOS coefficients are finite and a0 is 1. Sample rate is finite and positive. Frequency is finite, positive and below half the sample rate. Zero response gives NoValue. Errors follow L</ERRORS>. Example: C<< print sos_response_db_f32([[1, 0, 0, 1, 0, 0]], 1000, 48000), "\n"; >>

=head2 sos_filter

Filters samples through second-order sections and updates stream state. Return: undef; writes out and state. Call: C<sos_filter($sos, $state, $input, $out)>. Inputs: SOS coefficients and input samples are finite. Each a0 is 1. State has at least one two-value row per section. Out is at least as long as input. Initialize state to zeros for a new stream. Active state values must be finite. An empty SOS cascade copies input to out. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; sos_filter([[1, 0, 0, 1, 0, 0]], [[0, 0]], [0.1, 0.2], $out); >>

=head2 sos_filter_f32

Filters samples through second-order sections and updates stream state. Return: undef; writes out and state. Call: C<sos_filter_f32($sos, $state, $input, $out)>. Inputs: SOS coefficients and input samples are finite. Each a0 is 1. State has at least one two-value row per section. Out is at least as long as input. Initialize state to zeros for a new stream. Active state values must be finite. An empty SOS cascade copies input to out. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; sos_filter_f32([[1, 0, 0, 1, 0, 0]], [[0, 0]], [0.1, 0.2], $out); >>

=head2 weighted_band_levels

Adds A, C or Z corrections at exact band centres. Return: undef; writes weighted levels in dB to out. Call: C<weighted_band_levels($weighting, $fraction, $first_index, $band_levels, $out)>. Inputs: Weighting is 0, 1 or 2. Fraction is an unsigned 32-bit integer of at least 1. First index and all subsequent band indices fit signed 32-bit integers. Band levels are nonempty and finite. Out is at least as long as band levels. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; weighted_band_levels(0, 3, 0, [60, 60], $out); >>

=head2 weighted_band_levels_f32

Adds A, C or Z corrections at exact band centres. Return: undef; writes weighted levels in dB to out. Call: C<weighted_band_levels_f32($weighting, $fraction, $first_index, $band_levels, $out)>. Inputs: Weighting is 0, 1 or 2. Fraction is an unsigned 32-bit integer of at least 1. First index and all subsequent band indices fit signed 32-bit integers. Band levels are nonempty and finite. Out is at least as long as band levels. Errors follow L</ERRORS>. Example: C<< my $out = [0, 0]; weighted_band_levels_f32(0, 3, 0, [60, 60], $out); >>

=head2 weighted_total_level

Sums band energies after applying A, C or Z corrections. Return: Total weighted level in dB. Call: C<weighted_total_level($weighting, $fraction, $first_index, $band_levels)>. Inputs: Weighting is 0, 1 or 2. Fraction is an unsigned 32-bit integer of at least 1. First index and all subsequent band indices fit signed 32-bit integers. Band levels are nonempty and finite. Errors follow L</ERRORS>. Example: C<< print weighted_total_level(0, 3, 0, [60, 60]), "\n"; >>

=head2 weighted_total_level_f32

Sums band energies after applying A, C or Z corrections. Return: Total weighted level in dB. Call: C<weighted_total_level_f32($weighting, $fraction, $first_index, $band_levels)>. Inputs: Weighting is 0, 1 or 2. Fraction is an unsigned 32-bit integer of at least 1. First index and all subsequent band indices fit signed 32-bit integers. Band levels are nonempty and finite. Errors follow L</ERRORS>. Example: C<< print weighted_total_level_f32(0, 3, 0, [60, 60]), "\n"; >>

=head1 ERRORS

Nonzero C statuses throw subclasses of L<Math::RiceMath::Acoustics::Error>. C<Math::RiceMath::Acoustics::Error::InvalidInput> means an input is outside its domain. C<Math::RiceMath::Acoustics::Error::NoValue> means no result exists for the inputs. C<Math::RiceMath::Acoustics::Error::NullPointer> means a required C pointer was null. C<Math::RiceMath::Acoustics::Error::Panic> means the C boundary caught a Rust panic. C<Math::RiceMath::Acoustics::Error::UnknownError> means an unknown error kind. These last three classes indicate library faults. C<Math::RiceMath::Acoustics::Error::Ok> is the class for kind zero. Successful calls do not throw it. C<Math::RiceMath::Acoustics::Error::LibraryNotFound> means no native library was found. A bad explicit library path throws it during loading. Otherwise a function call throws it.

C errors provide methods C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and C<position>. Position is a zero-based C parameter index, including lengths and outputs. It is C<undef> when no parameter applies. Methods C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return optional numeric details. Absent details are C<undef>. Objects stringify to a message with kind, field and reason. C<LibraryNotFound> supplies only a message through stringification. Its other inherited accessors return C<undef>. Perl argument-count, array-reference and row-width errors are plain exceptions. Errors belong to each call. The library stores no global error state.

Catch errors with C<eval>. Save C<$@> at once. Check C<ref> before calling methods:

    my $error;
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
    if (ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput')) {
        print $error->field, ": ", $error->reason, "\n";
    }

=head1 NUMBER TYPES AND ACCURACY

Use Perl numbers for floating arguments. Unsuffixed calls use double precision. C<_f32> calls round floating inputs and results to single precision. Results are Perl numbers. Arrays and the C<band_edges> hash are described above. Use Perl integers for fraction, index, order, weighting and range. Fraction and order cross the C boundary as unsigned 32-bit integers. Index and first_index cross as signed 32-bit integers. Mode orders cross as unsigned 32-bit integers. Weighting and range are integer codes, not strings such as C<"A"> or C<"T20">. There is no special exact-decimal or numeric-string API. Use the documented numeric domains before passing a value through FFI.

The reference data uses 60 decimal digits for 35 functions. It has 1,072 double-precision rows and 1,063 single-precision rows. Perl tests compare results with the Rust core, including result bits and error details. The largest reported band_edges errors are 14.563 and 33.236 in units of C<eps * scale> for double and single precision. The corresponding limits are 64 and 256. These describe the test data. They are not accuracy guarantees for every input.

=head1 SEE ALSO

L<Math::RiceMath::Acoustics::Error>, L<Math::RiceMath::Acoustics::FFI>, L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-acoustics/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report issues at L<https://github.com/ricemath/ricemath-acoustics/issues>. The CPAN page is L<https://metacpan.org/pod/Math::RiceMath::Acoustics>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See the distribution LICENSE. Author home page: L<https://justanyone.com>.

=cut
