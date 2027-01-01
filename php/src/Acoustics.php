<?php
// DO NOT EDIT. Made by tools/gen_php.py from the C headers.
// Run python3 -I tools/gen_php.py to make this file again.

declare(strict_types=1);

namespace RiceMath\Acoustics;

use FFI;

/** The sound functions of the C library. Each method calls one C function. */
final class Acoustics
{
    private function __construct()
    {
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio`. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatio(float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio($ratio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio_f32`. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatioF32(float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio_f32($ratio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio`. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatio(float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio($ratio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32`. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatioF32(float $ratio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio_f32($ratio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db`. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDb(float $level): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db($level, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db_f32`. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDbF32(float $level): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db_f32($level, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db`. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDb(float $level): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db($level, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32`. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDbF32(float $level): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db_f32($level, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_sum`. @throws AcousticsException when the library rejects an input */
    public static function dbSum(array $levels): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'double', $levels);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_sum($levelsC, count($levels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_sum_f32`. @throws AcousticsException when the library rejects an input */
    public static function dbSumF32(array $levels): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'float', $levels);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_sum_f32($levelsC, count($levels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_mean`. @throws AcousticsException when the library rejects an input */
    public static function dbMean(array $levels): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'double', $levels);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_mean($levelsC, count($levels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_mean_f32`. @throws AcousticsException when the library rejects an input */
    public static function dbMeanF32(array $levels): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'float', $levels);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_mean_f32($levelsC, count($levels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_difference`. @throws AcousticsException when the library rejects an input */
    public static function dbDifference(float $total, float $background): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference($total, $background, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_db_difference_f32`. @throws AcousticsException when the library rejects an input */
    public static function dbDifferenceF32(float $total, float $background): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference_f32($total, $background, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAir(float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air($temperature, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air_f32`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAirF32(float $temperature): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air_f32($temperature, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_air_density`. @throws AcousticsException when the library rejects an input */
    public static function airDensity(float $temperature, float $pressure): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density($temperature, $pressure, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_air_density_f32`. @throws AcousticsException when the library rejects an input */
    public static function airDensityF32(float $temperature, float $pressure): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density_f32($temperature, $pressure, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air`. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAir(float $temperature, float $pressure): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air($temperature, $pressure, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air_f32`. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAirF32(float $temperature, float $pressure): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air_f32($temperature, $pressure, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_wavelength`. @throws AcousticsException when the library rejects an input */
    public static function wavelength(float $speed, float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength($speed, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_wavelength_f32`. @throws AcousticsException when the library rejects an input */
    public static function wavelengthF32(float $speed, float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength_f32($speed, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mass_law_normal`. @throws AcousticsException when the library rejects an input */
    public static function massLawNormal(float $surfaceMass, float $frequency, float $impedance): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal($surfaceMass, $frequency, $impedance, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mass_law_normal_f32`. @throws AcousticsException when the library rejects an input */
    public static function massLawNormalF32(float $surfaceMass, float $frequency, float $impedance): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal_f32($surfaceMass, $frequency, $impedance, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse`. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffuse(float $surfaceMass, float $frequency, float $impedance, float $limitAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse($surfaceMass, $frequency, $impedance, $limitAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse_f32`. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffuseF32(float $surfaceMass, float $frequency, float $impedance, float $limitAngle): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse_f32($surfaceMass, $frequency, $impedance, $limitAngle, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_critical_frequency`. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequency(float $speed, float $thickness, float $youngModulus, float $density, float $poissonRatio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency($speed, $thickness, $youngModulus, $density, $poissonRatio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_critical_frequency_f32`. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequencyF32(float $speed, float $thickness, float $youngModulus, float $density, float $poissonRatio): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency_f32($speed, $thickness, $youngModulus, $density, $poissonRatio, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exact_centre_frequency`. @throws AcousticsException when the library rejects an input */
    public static function exactCentreFrequency(int $fraction, int $index): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exact_centre_frequency($fraction, $index, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exact_centre_frequency_f32`. @throws AcousticsException when the library rejects an input */
    public static function exactCentreFrequencyF32(int $fraction, int $index): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exact_centre_frequency_f32($fraction, $index, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_edges`. @throws AcousticsException when the library rejects an input */
    public static function bandEdges(int $fraction, int $index): Band
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_acoustics_band');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_edges($fraction, $index, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new Band($out->lower, $out->centre, $out->upper);
    }

    /** Calls the C function `rm_acoustics_band_edges_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandEdgesF32(int $fraction, int $index): Band
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_acoustics_band_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_edges_f32($fraction, $index, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new Band($out->lower, $out->centre, $out->upper);
    }

    /** Calls the C function `rm_acoustics_band_index`. @throws AcousticsException when the library rejects an input */
    public static function bandIndex(int $fraction, float $frequency): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_index($fraction, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_index_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandIndexF32(int $fraction, float $frequency): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_index_f32($fraction, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_a_weighting`. @throws AcousticsException when the library rejects an input */
    public static function aWeighting(float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting($frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_a_weighting_f32`. @throws AcousticsException when the library rejects an input */
    public static function aWeightingF32(float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting_f32($frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_c_weighting`. @throws AcousticsException when the library rejects an input */
    public static function cWeighting(float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting($frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_c_weighting_f32`. @throws AcousticsException when the library rejects an input */
    public static function cWeightingF32(float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting_f32($frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_frequency_weighting`. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeighting(int $weighting, float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting($weighting, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_frequency_weighting_f32`. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeightingF32(int $weighting, float $frequency): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting_f32($weighting, $frequency, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_equivalent_level`. @throws AcousticsException when the library rejects an input */
    public static function equivalentLevel(array $pressures, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'double', $pressures);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_equivalent_level($pressuresC, count($pressures), $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_equivalent_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function equivalentLevelF32(array $pressures, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'float', $pressures);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_equivalent_level_f32($pressuresC, count($pressures), $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exposure_level`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevel(array $pressures, float $sampleRate, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'double', $pressures);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level($pressuresC, count($pressures), $sampleRate, $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exposure_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelF32(array $pressures, float $sampleRate, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'float', $pressures);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_f32($pressuresC, count($pressures), $sampleRate, $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeq(float $leq, float $duration): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq($leq, $duration, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq_f32`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeqF32(float $leq, float $duration): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq_f32($leq, $duration, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exceedance_level`. @throws AcousticsException when the library rejects an input */
    public static function exceedanceLevel(array &$levels, float $percent): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'double', $levels);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exceedance_level($levelsC, count($levels), $percent, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $levels = Native::read($levelsC, count($levels));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exceedance_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function exceedanceLevelF32(array &$levels, float $percent): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'float', $levels);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exceedance_level_f32($levelsC, count($levels), $percent, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $levels = Native::read($levelsC, count($levels));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_absorption_area`. @throws AcousticsException when the library rejects an input */
    public static function absorptionArea(array $areas, array $coefficients): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'double', $areas);
        $coefficientsC = Native::array($ffi, 'double', $coefficients);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_absorption_area($areasC, count($areas), $coefficientsC, count($coefficients), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_absorption_area_f32`. @throws AcousticsException when the library rejects an input */
    public static function absorptionAreaF32(array $areas, array $coefficients): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'float', $areas);
        $coefficientsC = Native::array($ffi, 'float', $coefficients);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_absorption_area_f32($areasC, count($areas), $coefficientsC, count($coefficients), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mean_absorption_coefficient`. @throws AcousticsException when the library rejects an input */
    public static function meanAbsorptionCoefficient(array $areas, array $coefficients): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'double', $areas);
        $coefficientsC = Native::array($ffi, 'double', $coefficients);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_absorption_coefficient($areasC, count($areas), $coefficientsC, count($coefficients), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mean_absorption_coefficient_f32`. @throws AcousticsException when the library rejects an input */
    public static function meanAbsorptionCoefficientF32(array $areas, array $coefficients): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'float', $areas);
        $coefficientsC = Native::array($ffi, 'float', $coefficients);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_absorption_coefficient_f32($areasC, count($areas), $coefficientsC, count($coefficients), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time`. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTime(float $volume, float $absorptionArea, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time($volume, $absorptionArea, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTimeF32(float $volume, float $absorptionArea, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time_f32($volume, $absorptionArea, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time`. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTime(float $volume, float $surfaceArea, float $meanCoefficient, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time($volume, $surfaceArea, $meanCoefficient, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTimeF32(float $volume, float $surfaceArea, float $meanCoefficient, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time_f32($volume, $surfaceArea, $meanCoefficient, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_millington_reverberation_time`. @throws AcousticsException when the library rejects an input */
    public static function millingtonReverberationTime(float $volume, array $areas, array $coefficients, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'double', $areas);
        $coefficientsC = Native::array($ffi, 'double', $coefficients);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_millington_reverberation_time($volume, $areasC, count($areas), $coefficientsC, count($coefficients), $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_millington_reverberation_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function millingtonReverberationTimeF32(float $volume, array $areas, array $coefficients, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'float', $areas);
        $coefficientsC = Native::array($ffi, 'float', $coefficients);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_millington_reverberation_time_f32($volume, $areasC, count($areas), $coefficientsC, count($coefficients), $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_schroeder_decay`. @throws AcousticsException when the library rejects an input */
    public static function schroederDecay(array $impulse, int $outLen): array
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_decay($impulseC, count($impulse), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_schroeder_decay_f32`. @throws AcousticsException when the library rejects an input */
    public static function schroederDecayF32(array $impulse, int $outLen): array
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_decay_f32($impulseC, count($impulse), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_decay_time`. @throws AcousticsException when the library rejects an input */
    public static function decayTime(array $impulse, float $sampleRate, int $range): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $scratchLen = count($impulse);
        $scratch = $ffi->new('double[' . max(1, $scratchLen) . ']');
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_decay_time($impulseC, count($impulse), $sampleRate, $range, $scratch, $scratchLen, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_decay_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function decayTimeF32(array $impulse, float $sampleRate, int $range): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $scratchLen = count($impulse);
        $scratch = $ffi->new('float[' . max(1, $scratchLen) . ']');
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_decay_time_f32($impulseC, count($impulse), $sampleRate, $range, $scratch, $scratchLen, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_decay_time_between`. @throws AcousticsException when the library rejects an input */
    public static function decayTimeBetween(array $impulse, float $sampleRate, float $startDb, float $endDb): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $scratchLen = count($impulse);
        $scratch = $ffi->new('double[' . max(1, $scratchLen) . ']');
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_decay_time_between($impulseC, count($impulse), $sampleRate, $startDb, $endDb, $scratch, $scratchLen, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_decay_time_between_f32`. @throws AcousticsException when the library rejects an input */
    public static function decayTimeBetweenF32(array $impulse, float $sampleRate, float $startDb, float $endDb): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $scratchLen = count($impulse);
        $scratch = $ffi->new('float[' . max(1, $scratchLen) . ']');
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_decay_time_between_f32($impulseC, count($impulse), $sampleRate, $startDb, $endDb, $scratch, $scratchLen, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_clarity`. @throws AcousticsException when the library rejects an input */
    public static function clarity(array $impulse, float $sampleRate, float $earlyTime): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_clarity($impulseC, count($impulse), $sampleRate, $earlyTime, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_clarity_f32`. @throws AcousticsException when the library rejects an input */
    public static function clarityF32(array $impulse, float $sampleRate, float $earlyTime): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_clarity_f32($impulseC, count($impulse), $sampleRate, $earlyTime, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_definition`. @throws AcousticsException when the library rejects an input */
    public static function definition(array $impulse, float $sampleRate, float $earlyTime): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_definition($impulseC, count($impulse), $sampleRate, $earlyTime, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_definition_f32`. @throws AcousticsException when the library rejects an input */
    public static function definitionF32(array $impulse, float $sampleRate, float $earlyTime): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_definition_f32($impulseC, count($impulse), $sampleRate, $earlyTime, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_centre_time`. @throws AcousticsException when the library rejects an input */
    public static function centreTime(array $impulse, float $sampleRate): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'double', $impulse);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_centre_time($impulseC, count($impulse), $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_centre_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function centreTimeF32(array $impulse, float $sampleRate): float
    {
        $ffi = Native::ffi();
        $impulseC = Native::array($ffi, 'float', $impulse);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_centre_time_f32($impulseC, count($impulse), $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air`. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAir(float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air($vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air_f32`. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAirF32(float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air_f32($vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air`. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAir(float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air($vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32`. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAirF32(float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air_f32($vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAir(float $temperature, float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air($temperature, $vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAirF32(float $temperature, float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air_f32($temperature, $vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_humid_air_density`. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensity(float $temperature, float $pressure, float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density($temperature, $pressure, $vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_humid_air_density_f32`. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensityF32(float $temperature, float $pressure, float $vapourFraction): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density_f32($temperature, $pressure, $vapourFraction, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_filter`. @throws AcousticsException when the library rejects an input */
    public static function bandFilter(int $fraction, int $index, int $order, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_filter($fraction, $index, $order, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_filter_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandFilterF32(int $fraction, int $index, int $order, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_filter_f32($fraction, $index, $order, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_exponential_mean_squares`. @throws AcousticsException when the library rejects an input */
    public static function exponentialMeanSquares(array $pressures, float $sampleRate, float $timeConstant, int $outLen): array
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'double', $pressures);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exponential_mean_squares($pressuresC, count($pressures), $sampleRate, $timeConstant, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_exponential_mean_squares_f32`. @throws AcousticsException when the library rejects an input */
    public static function exponentialMeanSquaresF32(array $pressures, float $sampleRate, float $timeConstant, int $outLen): array
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'float', $pressures);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exponential_mean_squares_f32($pressuresC, count($pressures), $sampleRate, $timeConstant, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_max_time_weighted_level`. @throws AcousticsException when the library rejects an input */
    public static function maxTimeWeightedLevel(array $pressures, float $sampleRate, float $timeConstant, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'double', $pressures);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_max_time_weighted_level($pressuresC, count($pressures), $sampleRate, $timeConstant, $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_max_time_weighted_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function maxTimeWeightedLevelF32(array $pressures, float $sampleRate, float $timeConstant, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'float', $pressures);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_max_time_weighted_level_f32($pressuresC, count($pressures), $sampleRate, $timeConstant, $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_peak_level`. @throws AcousticsException when the library rejects an input */
    public static function peakLevel(array $pressures, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'double', $pressures);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_peak_level($pressuresC, count($pressures), $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_peak_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function peakLevelF32(array $pressures, float $reference): float
    {
        $ffi = Native::ffi();
        $pressuresC = Native::array($ffi, 'float', $pressures);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_peak_level_f32($pressuresC, count($pressures), $reference, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_daily_exposure_level`. @throws AcousticsException when the library rejects an input */
    public static function dailyExposureLevel(array $levels, array $durations, float $referenceDuration): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'double', $levels);
        $durationsC = Native::array($ffi, 'double', $durations);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_daily_exposure_level($levelsC, count($levels), $durationsC, count($durations), $referenceDuration, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_daily_exposure_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function dailyExposureLevelF32(array $levels, array $durations, float $referenceDuration): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'float', $levels);
        $durationsC = Native::array($ffi, 'float', $durations);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_daily_exposure_level_f32($levelsC, count($levels), $durationsC, count($durations), $referenceDuration, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_noise_dose`. @throws AcousticsException when the library rejects an input */
    public static function noiseDose(array $levels, array $durations, float $criterionLevel, float $criterionDuration, float $exchangeRate, float $threshold): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'double', $levels);
        $durationsC = Native::array($ffi, 'double', $durations);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_noise_dose($levelsC, count($levels), $durationsC, count($durations), $criterionLevel, $criterionDuration, $exchangeRate, $threshold, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_noise_dose_f32`. @throws AcousticsException when the library rejects an input */
    public static function noiseDoseF32(array $levels, array $durations, float $criterionLevel, float $criterionDuration, float $exchangeRate, float $threshold): float
    {
        $ffi = Native::ffi();
        $levelsC = Native::array($ffi, 'float', $levels);
        $durationsC = Native::array($ffi, 'float', $durations);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_noise_dose_f32($levelsC, count($levels), $durationsC, count($durations), $criterionLevel, $criterionDuration, $exchangeRate, $threshold, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_allowed_duration`. @throws AcousticsException when the library rejects an input */
    public static function allowedDuration(float $level, float $criterionLevel, float $criterionDuration, float $exchangeRate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration($level, $criterionLevel, $criterionDuration, $exchangeRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_allowed_duration_f32`. @throws AcousticsException when the library rejects an input */
    public static function allowedDurationF32(float $level, float $criterionLevel, float $criterionDuration, float $exchangeRate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration_f32($level, $criterionLevel, $criterionDuration, $exchangeRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_dose_to_twa`. @throws AcousticsException when the library rejects an input */
    public static function doseToTwa(float $dose, float $criterionLevel, float $exchangeRate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa($dose, $criterionLevel, $exchangeRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_dose_to_twa_f32`. @throws AcousticsException when the library rejects an input */
    public static function doseToTwaF32(float $dose, float $criterionLevel, float $exchangeRate): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa_f32($dose, $criterionLevel, $exchangeRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area`. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionArea(float $volume, float $reverberationTime, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area($volume, $reverberationTime, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area_f32`. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionAreaF32(float $volume, float $reverberationTime, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area_f32($volume, $reverberationTime, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient`. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficient(float $volume, float $surfaceArea, float $reverberationTime, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient($volume, $surfaceArea, $reverberationTime, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient_f32`. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficientF32(float $volume, float $surfaceArea, float $reverberationTime, float $speed, float $attenuation): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient_f32($volume, $surfaceArea, $reverberationTime, $speed, $attenuation, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_room_constant`. @throws AcousticsException when the library rejects an input */
    public static function roomConstant(float $absorptionArea, float $meanCoefficient): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant($absorptionArea, $meanCoefficient, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_room_constant_f32`. @throws AcousticsException when the library rejects an input */
    public static function roomConstantF32(float $absorptionArea, float $meanCoefficient): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant_f32($absorptionArea, $meanCoefficient, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_critical_distance`. @throws AcousticsException when the library rejects an input */
    public static function criticalDistance(float $directivity, float $roomConstant): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance($directivity, $roomConstant, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_critical_distance_f32`. @throws AcousticsException when the library rejects an input */
    public static function criticalDistanceF32(float $directivity, float $roomConstant): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance_f32($directivity, $roomConstant, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level`. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevel(float $powerLevel, float $directivity, float $distance, float $roomConstant): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level($powerLevel, $directivity, $distance, $roomConstant, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevelF32(float $powerLevel, float $directivity, float $distance, float $roomConstant): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level_f32($powerLevel, $directivity, $distance, $roomConstant, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency`. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequency(float $reverberationTime, float $volume, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency($reverberationTime, $volume, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency_f32`. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequencyF32(float $reverberationTime, float $volume, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency_f32($reverberationTime, $volume, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_rectangular_mode_frequency`. @throws AcousticsException when the library rejects an input */
    public static function rectangularModeFrequency(array $lengths, array $orders, float $speed): float
    {
        $ffi = Native::ffi();
        $lengthsC = Native::array($ffi, 'double', $lengths);
        $ordersC = Native::array($ffi, 'uint32_t', $orders);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_rectangular_mode_frequency($lengthsC, count($lengths), $ordersC, count($orders), $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_rectangular_mode_frequency_f32`. @throws AcousticsException when the library rejects an input */
    public static function rectangularModeFrequencyF32(array $lengths, array $orders, float $speed): float
    {
        $ffi = Native::ffi();
        $lengthsC = Native::array($ffi, 'float', $lengths);
        $ordersC = Native::array($ffi, 'uint32_t', $orders);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_rectangular_mode_frequency_f32($lengthsC, count($lengths), $ordersC, count($orders), $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mode_count`. @throws AcousticsException when the library rejects an input */
    public static function modeCount(float $volume, float $area, float $edgeLength, float $frequency, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count($volume, $area, $edgeLength, $frequency, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mode_count_f32`. @throws AcousticsException when the library rejects an input */
    public static function modeCountF32(float $volume, float $area, float $edgeLength, float $frequency, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count_f32($volume, $area, $edgeLength, $frequency, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_modal_density`. @throws AcousticsException when the library rejects an input */
    public static function modalDensity(float $volume, float $area, float $edgeLength, float $frequency, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density($volume, $area, $edgeLength, $frequency, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_modal_density_f32`. @throws AcousticsException when the library rejects an input */
    public static function modalDensityF32(float $volume, float $area, float $edgeLength, float $frequency, float $speed): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density_f32($volume, $area, $edgeLength, $frequency, $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mean_free_path`. @throws AcousticsException when the library rejects an input */
    public static function meanFreePath(float $volume, float $area): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path($volume, $area, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_mean_free_path_f32`. @throws AcousticsException when the library rejects an input */
    public static function meanFreePathF32(float $volume, float $area): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path_f32($volume, $area, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_fitzroy_reverberation_time`. @throws AcousticsException when the library rejects an input */
    public static function fitzroyReverberationTime(float $volume, array $areas, array $coefficients, float $speed): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'double', $areas);
        $coefficientsC = Native::array($ffi, 'double', $coefficients);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_fitzroy_reverberation_time($volume, $areasC, count($areas), $coefficientsC, count($coefficients), $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_fitzroy_reverberation_time_f32`. @throws AcousticsException when the library rejects an input */
    public static function fitzroyReverberationTimeF32(float $volume, array $areas, array $coefficients, float $speed): float
    {
        $ffi = Native::ffi();
        $areasC = Native::array($ffi, 'float', $areas);
        $coefficientsC = Native::array($ffi, 'float', $coefficients);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_fitzroy_reverberation_time_f32($volume, $areasC, count($areas), $coefficientsC, count($coefficients), $speed, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_weighting_filter`. @throws AcousticsException when the library rejects an input */
    public static function weightingFilter(int $weighting, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighting_filter($weighting, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_weighting_filter_f32`. @throws AcousticsException when the library rejects an input */
    public static function weightingFilterF32(int $weighting, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighting_filter_f32($weighting, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sos_response_db`. @throws AcousticsException when the library rejects an input */
    public static function sosResponseDb(array $sos, float $frequency, float $sampleRate): float
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sos_response_db($sosC, intdiv(count($sos), 6), $frequency, $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sos_response_db_f32`. @throws AcousticsException when the library rejects an input */
    public static function sosResponseDbF32(array $sos, float $frequency, float $sampleRate): float
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sos_response_db_f32($sosC, intdiv(count($sos), 6), $frequency, $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_sos_filter`. @throws AcousticsException when the library rejects an input */
    public static function sosFilter(array $sos, array &$state, array $input, int $outLen): array
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $inputC = Native::array($ffi, 'double', $input);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sos_filter($sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $inputC, count($input), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_sos_filter_f32`. @throws AcousticsException when the library rejects an input */
    public static function sosFilterF32(array $sos, array &$state, array $input, int $outLen): array
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $inputC = Native::array($ffi, 'float', $input);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sos_filter_f32($sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $inputC, count($input), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_weighted_band_levels`. @throws AcousticsException when the library rejects an input */
    public static function weightedBandLevels(int $weighting, int $fraction, int $firstIndex, array $bandLevels, int $outLen): array
    {
        $ffi = Native::ffi();
        $bandLevelsC = Native::array($ffi, 'double', $bandLevels);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_band_levels($weighting, $fraction, $firstIndex, $bandLevelsC, count($bandLevels), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_weighted_band_levels_f32`. @throws AcousticsException when the library rejects an input */
    public static function weightedBandLevelsF32(int $weighting, int $fraction, int $firstIndex, array $bandLevels, int $outLen): array
    {
        $ffi = Native::ffi();
        $bandLevelsC = Native::array($ffi, 'float', $bandLevels);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_band_levels_f32($weighting, $fraction, $firstIndex, $bandLevelsC, count($bandLevels), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_weighted_total_level`. @throws AcousticsException when the library rejects an input */
    public static function weightedTotalLevel(int $weighting, int $fraction, int $firstIndex, array $bandLevels): float
    {
        $ffi = Native::ffi();
        $bandLevelsC = Native::array($ffi, 'double', $bandLevels);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_total_level($weighting, $fraction, $firstIndex, $bandLevelsC, count($bandLevels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_weighted_total_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function weightedTotalLevelF32(int $weighting, int $fraction, int $firstIndex, array $bandLevels): float
    {
        $ffi = Native::ffi();
        $bandLevelsC = Native::array($ffi, 'float', $bandLevels);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_total_level_f32($weighting, $fraction, $firstIndex, $bandLevelsC, count($bandLevels), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_highest_band_index`. @throws AcousticsException when the library rejects an input */
    public static function highestBandIndex(int $fraction, float $sampleRate): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_highest_band_index($fraction, $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_highest_band_index_f32`. @throws AcousticsException when the library rejects an input */
    public static function highestBandIndexF32(int $fraction, float $sampleRate): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_highest_band_index_f32($fraction, $sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_calibration_factor`. @throws AcousticsException when the library rejects an input */
    public static function calibrationFactor(array $samples, float $knownRms): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_calibration_factor($samplesC, count($samples), $knownRms, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_calibration_factor_f32`. @throws AcousticsException when the library rejects an input */
    public static function calibrationFactorF32(array $samples, float $knownRms): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_calibration_factor_f32($samplesC, count($samples), $knownRms, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_calibration_level_u`. @throws AcousticsException when the library rejects an input */
    public static function calibrationLevelU(float $calibration, float $calibrationU): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_calibration_level_u($calibration, $calibrationU, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_calibration_level_u_f32`. @throws AcousticsException when the library rejects an input */
    public static function calibrationLevelUF32(float $calibration, float $calibrationU): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_calibration_level_u_f32($calibration, $calibrationU, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_bank_design`. @throws AcousticsException when the library rejects an input */
    public static function bandBankDesign(int $fraction, int $firstIndex, int $order, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_design($fraction, $firstIndex, $order, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_bank_design_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandBankDesignF32(int $fraction, int $firstIndex, int $order, float $sampleRate, array &$sos): int
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_design_f32($fraction, $firstIndex, $order, $sampleRate, $sosC, intdiv(count($sos), 6), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_band_bank_accumulate`. @throws AcousticsException when the library rejects an input */
    public static function bandBankAccumulate(int $order, array $sos, array &$state, array $samples, float $calibration, array &$energy): void
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $samplesC = Native::array($ffi, 'double', $samples);
        $energyC = Native::array($ffi, 'double', $energy);
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_accumulate($order, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $samplesC, count($samples), $calibration, $energyC, count($energy), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        $energy = Native::read($energyC, count($energy));
    }

    /** Calls the C function `rm_acoustics_band_bank_accumulate_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandBankAccumulateF32(int $order, array $sos, array &$state, array $samples, float $calibration, array &$energy): void
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $samplesC = Native::array($ffi, 'float', $samples);
        $energyC = Native::array($ffi, 'float', $energy);
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_accumulate_f32($order, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $samplesC, count($samples), $calibration, $energyC, count($energy), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        $energy = Native::read($energyC, count($energy));
    }

    /** Calls the C function `rm_acoustics_band_bank_levels`. @throws AcousticsException when the library rejects an input */
    public static function bandBankLevels(array $energy, int $count, float $reference, int $outLen): array
    {
        $ffi = Native::ffi();
        $energyC = Native::array($ffi, 'double', $energy);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_levels($energyC, count($energy), $count, $reference, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_band_bank_levels_f32`. @throws AcousticsException when the library rejects an input */
    public static function bandBankLevelsF32(array $energy, int $count, float $reference, int $outLen): array
    {
        $ffi = Native::ffi();
        $energyC = Native::array($ffi, 'float', $energy);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_band_bank_levels_f32($energyC, count($energy), $count, $reference, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_recording_band_levels`. @throws AcousticsException when the library rejects an input */
    public static function recordingBandLevels(int $fraction, int $firstIndex, int $order, array $samples, float $sampleRate, float $calibration, float $reference, array &$sos, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_band_levels($fraction, $firstIndex, $order, $samplesC, count($samples), $sampleRate, $calibration, $reference, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_recording_band_levels_f32`. @throws AcousticsException when the library rejects an input */
    public static function recordingBandLevelsF32(int $fraction, int $firstIndex, int $order, array $samples, float $sampleRate, float $calibration, float $reference, array &$sos, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_band_levels_f32($fraction, $firstIndex, $order, $samplesC, count($samples), $sampleRate, $calibration, $reference, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_weighted_energy_accumulate`. @throws AcousticsException when the library rejects an input */
    public static function weightedEnergyAccumulate(array $sos, array &$state, array $samples, float $calibration, float &$energy): void
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $samplesC = Native::array($ffi, 'double', $samples);
        $energyC = $ffi->new('double');
        $energyC->cdata = $energy;
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_energy_accumulate($sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $samplesC, count($samples), $calibration, FFI::addr($energyC), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        $energy = $energyC->cdata;
    }

    /** Calls the C function `rm_acoustics_weighted_energy_accumulate_f32`. @throws AcousticsException when the library rejects an input */
    public static function weightedEnergyAccumulateF32(array $sos, array &$state, array $samples, float $calibration, float &$energy): void
    {
        $ffi = Native::ffi();
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $samplesC = Native::array($ffi, 'float', $samples);
        $energyC = $ffi->new('float');
        $energyC->cdata = $energy;
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_weighted_energy_accumulate_f32($sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $samplesC, count($samples), $calibration, FFI::addr($energyC), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        $energy = $energyC->cdata;
    }

    /** Calls the C function `rm_acoustics_recording_total_level`. @throws AcousticsException when the library rejects an input */
    public static function recordingTotalLevel(int $weighting, array $samples, float $sampleRate, float $calibration, float $reference, array &$sos, array &$state): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_total_level($weighting, $samplesC, count($samples), $sampleRate, $calibration, $reference, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_recording_total_level_f32`. @throws AcousticsException when the library rejects an input */
    public static function recordingTotalLevelF32(int $weighting, array $samples, float $sampleRate, float $calibration, float $reference, array &$sos, array &$state): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_total_level_f32($weighting, $samplesC, count($samples), $sampleRate, $calibration, $reference, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_recording_level_series`. @throws AcousticsException when the library rejects an input */
    public static function recordingLevelSeries(int $weighting, array $samples, float $sampleRate, float $calibration, float $reference, float $timeConstant, array &$sos, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $sosC = Native::array($ffi, 'double', $sos);
        $stateC = Native::array($ffi, 'double', $state);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_level_series($weighting, $samplesC, count($samples), $sampleRate, $calibration, $reference, $timeConstant, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_recording_level_series_f32`. @throws AcousticsException when the library rejects an input */
    public static function recordingLevelSeriesF32(int $weighting, array $samples, float $sampleRate, float $calibration, float $reference, float $timeConstant, array &$sos, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $sosC = Native::array($ffi, 'float', $sos);
        $stateC = Native::array($ffi, 'float', $state);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_recording_level_series_f32($weighting, $samplesC, count($samples), $sampleRate, $calibration, $reference, $timeConstant, $sosC, intdiv(count($sos), 6), $stateC, intdiv(count($state), 2), $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        $sos = Native::read($sosC, count($sos));
        $state = Native::read($stateC, count($state));
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_channel_weights`. @throws AcousticsException when the library rejects an input */
    public static function channelWeights(int $layout, array &$weights): int
    {
        $ffi = Native::ffi();
        $weightsC = Native::array($ffi, 'double', $weights);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_channel_weights($layout, $weightsC, count($weights), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $weights = Native::read($weightsC, count($weights));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_channel_weights_f32`. @throws AcousticsException when the library rejects an input */
    public static function channelWeightsF32(int $layout, array &$weights): int
    {
        $ffi = Native::ffi();
        $weightsC = Native::array($ffi, 'float', $weights);
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_channel_weights_f32($layout, $weightsC, count($weights), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $weights = Native::read($weightsC, count($weights));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_k_weighting_design`. @throws AcousticsException when the library rejects an input */
    public static function kWeightingDesign(float $sampleRate, int $outLen): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_k_weighting_design($sampleRate, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_k_weighting_design_f32`. @throws AcousticsException when the library rejects an input */
    public static function kWeightingDesignF32(float $sampleRate, int $outLen): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_k_weighting_design_f32($sampleRate, $out, $outLen, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::read($out, $outLen);
    }

    /** Calls the C function `rm_acoustics_segment_length`. @throws AcousticsException when the library rejects an input */
    public static function segmentLength(float $sampleRate): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_segment_length($sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_segment_length_f32`. @throws AcousticsException when the library rejects an input */
    public static function segmentLengthF32(float $sampleRate): int
    {
        $ffi = Native::ffi();
        $out = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_segment_length_f32($sampleRate, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_segment_powers`. @throws AcousticsException when the library rejects an input */
    public static function segmentPowers(array $samples, int $frames, int $channelCount, array $weights, float $sampleRate, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $weightsC = Native::array($ffi, 'double', $weights);
        $stateC = Native::array($ffi, 'double', $state);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_segment_powers($samplesC, count($samples), $frames, $channelCount, $weightsC, count($weights), $sampleRate, $stateC, intdiv(count($state), 4), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_segment_powers_f32`. @throws AcousticsException when the library rejects an input */
    public static function segmentPowersF32(array $samples, int $frames, int $channelCount, array $weights, float $sampleRate, array &$state, int $outLen): array
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $weightsC = Native::array($ffi, 'float', $weights);
        $stateC = Native::array($ffi, 'float', $state);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_segment_powers_f32($samplesC, count($samples), $frames, $channelCount, $weightsC, count($weights), $sampleRate, $stateC, intdiv(count($state), 2), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        $state = Native::read($stateC, count($state));
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_loudness_from_power`. @throws AcousticsException when the library rejects an input */
    public static function loudnessFromPower(float $power): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_loudness_from_power($power, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_loudness_from_power_f32`. @throws AcousticsException when the library rejects an input */
    public static function loudnessFromPowerF32(float $power): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_loudness_from_power_f32($power, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_loudness_from_power_u`. @throws AcousticsException when the library rejects an input */
    public static function loudnessFromPowerU(float $power, float $powerU): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_loudness_from_power_u($power, $powerU, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_loudness_from_power_u_f32`. @throws AcousticsException when the library rejects an input */
    public static function loudnessFromPowerUF32(float $power, float $powerU): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_loudness_from_power_u_f32($power, $powerU, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_windowed_loudness`. @throws AcousticsException when the library rejects an input */
    public static function windowedLoudness(array $segments, int $window, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'double', $segments);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_windowed_loudness($segmentsC, count($segments), $window, $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_windowed_loudness_f32`. @throws AcousticsException when the library rejects an input */
    public static function windowedLoudnessF32(array $segments, int $window, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'float', $segments);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_windowed_loudness_f32($segmentsC, count($segments), $window, $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_momentary_loudness_series`. @throws AcousticsException when the library rejects an input */
    public static function momentaryLoudnessSeries(array $segments, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'double', $segments);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_momentary_loudness_series($segmentsC, count($segments), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_momentary_loudness_series_f32`. @throws AcousticsException when the library rejects an input */
    public static function momentaryLoudnessSeriesF32(array $segments, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'float', $segments);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_momentary_loudness_series_f32($segmentsC, count($segments), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_short_term_loudness_series`. @throws AcousticsException when the library rejects an input */
    public static function shortTermLoudnessSeries(array $segments, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'double', $segments);
        $out = $ffi->new('double[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_short_term_loudness_series($segmentsC, count($segments), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_short_term_loudness_series_f32`. @throws AcousticsException when the library rejects an input */
    public static function shortTermLoudnessSeriesF32(array $segments, int $outLen): array
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'float', $segments);
        $out = $ffi->new('float[' . max(1, $outLen) . ']');
        $written = $ffi->new('size_t');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_short_term_loudness_series_f32($segmentsC, count($segments), $out, $outLen, FFI::addr($written), FFI::addr($detail));
        Native::check($status, $detail);
        return ['out' => Native::read($out, $outLen), 'written' => $written->cdata];
    }

    /** Calls the C function `rm_acoustics_integrated_loudness`. @throws AcousticsException when the library rejects an input */
    public static function integratedLoudness(array $segments): float
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'double', $segments);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_integrated_loudness($segmentsC, count($segments), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_integrated_loudness_f32`. @throws AcousticsException when the library rejects an input */
    public static function integratedLoudnessF32(array $segments): float
    {
        $ffi = Native::ffi();
        $segmentsC = Native::array($ffi, 'float', $segments);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_integrated_loudness_f32($segmentsC, count($segments), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_programme_loudness`. @throws AcousticsException when the library rejects an input */
    public static function programmeLoudness(int $layout, array $samples, int $frames, float $sampleRate, array &$segments): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'double', $samples);
        $segmentsC = Native::array($ffi, 'double', $segments);
        $out = $ffi->new('double');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_programme_loudness($layout, $samplesC, count($samples), $frames, $sampleRate, $segmentsC, count($segments), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $segments = Native::read($segmentsC, count($segments));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_programme_loudness_f32`. @throws AcousticsException when the library rejects an input */
    public static function programmeLoudnessF32(int $layout, array $samples, int $frames, float $sampleRate, array &$segments): float
    {
        $ffi = Native::ffi();
        $samplesC = Native::array($ffi, 'float', $samples);
        $segmentsC = Native::array($ffi, 'float', $segments);
        $out = $ffi->new('float');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_programme_loudness_f32($layout, $samplesC, count($samples), $frames, $sampleRate, $segmentsC, count($segments), FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        $segments = Native::read($segmentsC, count($segments));
        return $out->cdata;
    }

    /** Calls the C function `rm_acoustics_error_kind`. */
    public static function errorKind(int $code): int
    {
        return Native::ffi()->rm_acoustics_error_kind($code);
    }

    /** Calls the C function `rm_acoustics_error_kind_name`. */
    public static function errorKindName(int $code): string
    {
        $r = Native::ffi()->rm_acoustics_error_kind_name($code);
        return is_string($r) ? $r : FFI::string($r);
    }

    /** Calls the C function `rm_acoustics_version`. */
    public static function version(): string
    {
        $r = Native::ffi()->rm_acoustics_version();
        return is_string($r) ? $r : FFI::string($r);
    }

    /** Calls the C function `rm_acoustics_air_density_u`. @throws AcousticsException when the library rejects an input */
    public static function airDensityU(Measured $temperature, Measured $pressure): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density_u($temperatureC, $pressureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_air_density_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function airDensityPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_air_density_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function airDensityF32U(Measured $temperature, Measured $pressure): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured_f32');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured_f32');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density_f32_u($temperatureC, $pressureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_air_density_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function airDensityF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_air_density_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air_u`. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAirU(Measured $temperature, Measured $pressure): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air_u($temperatureC, $pressureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAirPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAirF32U(Measured $temperature, Measured $pressure): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured_f32');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured_f32');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air_f32_u($temperatureC, $pressureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_characteristic_impedance_air_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function characteristicImpedanceAirF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_characteristic_impedance_air_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_u`. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAirU(Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $vapourFractionC = $ffi->new('rm_measured');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air_u($vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAirPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAirF32U(Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $vapourFractionC = $ffi->new('rm_measured_f32');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air_f32_u($vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function heatCapacityRatioHumidAirF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_humid_air_density_u`. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensityU(Measured $temperature, Measured $pressure, Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $vapourFractionC = $ffi->new('rm_measured');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density_u($temperatureC, $pressureC, $vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_humid_air_density_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensityPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_humid_air_density_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensityF32U(Measured $temperature, Measured $pressure, Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured_f32');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $pressureC = $ffi->new('rm_measured_f32');
        $pressureC->value = $pressure->value;
        $pressureC->std_dev = $pressure->stdDev;
        $vapourFractionC = $ffi->new('rm_measured_f32');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density_f32_u($temperatureC, $pressureC, $vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_humid_air_density_f32_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function humidAirDensityF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_humid_air_density_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air_u`. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAirU(Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $vapourFractionC = $ffi->new('rm_measured');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air_u($vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAirPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAirF32U(Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $vapourFractionC = $ffi->new('rm_measured_f32');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air_f32_u($vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_molar_mass_humid_air_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function molarMassHumidAirF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_molar_mass_humid_air_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air_u`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAirU(Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air_u($temperatureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAirPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAirF32U(Measured $temperature): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured_f32');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air_f32_u($temperatureC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_air_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundAirF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_air_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air_u`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAirU(Measured $temperature, Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $vapourFractionC = $ffi->new('rm_measured');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air_u($temperatureC, $vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAirPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAirF32U(Measured $temperature, Measured $vapourFraction): MeasuredResult
    {
        $ffi = Native::ffi();
        $temperatureC = $ffi->new('rm_measured_f32');
        $temperatureC->value = $temperature->value;
        $temperatureC->std_dev = $temperature->stdDev;
        $vapourFractionC = $ffi->new('rm_measured_f32');
        $vapourFractionC->value = $vapourFraction->value;
        $vapourFractionC->std_dev = $vapourFraction->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air_f32_u($temperatureC, $vapourFractionC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function speedOfSoundHumidAirF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_speed_of_sound_humid_air_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_wavelength_u`. @throws AcousticsException when the library rejects an input */
    public static function wavelengthU(Measured $speed, Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength_u($speedC, $frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_wavelength_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function wavelengthPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_wavelength_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function wavelengthF32U(Measured $speed, Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength_f32_u($speedC, $frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_wavelength_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function wavelengthF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_wavelength_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db_u`. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDbU(Measured $level): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db_u($levelC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDbPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDbF32U(Measured $level): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured_f32');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db_f32_u($levelC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function amplitudeRatioFromDbF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_amplitude_ratio_from_db_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_difference_u`. @throws AcousticsException when the library rejects an input */
    public static function dbDifferenceU(Measured $total, Measured $background): MeasuredResult
    {
        $ffi = Native::ffi();
        $totalC = $ffi->new('rm_measured');
        $totalC->value = $total->value;
        $totalC->std_dev = $total->stdDev;
        $backgroundC = $ffi->new('rm_measured');
        $backgroundC->value = $background->value;
        $backgroundC->std_dev = $background->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference_u($totalC, $backgroundC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_difference_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function dbDifferencePropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_difference_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function dbDifferenceF32U(Measured $total, Measured $background): MeasuredResult
    {
        $ffi = Native::ffi();
        $totalC = $ffi->new('rm_measured_f32');
        $totalC->value = $total->value;
        $totalC->std_dev = $total->stdDev;
        $backgroundC = $ffi->new('rm_measured_f32');
        $backgroundC->value = $background->value;
        $backgroundC->std_dev = $background->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference_f32_u($totalC, $backgroundC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_difference_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function dbDifferenceF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_difference_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio_u`. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatioU(Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $ratioC = $ffi->new('rm_measured');
        $ratioC->value = $ratio->value;
        $ratioC->std_dev = $ratio->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio_u($ratioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatioF32U(Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $ratioC = $ffi->new('rm_measured_f32');
        $ratioC->value = $ratio->value;
        $ratioC->std_dev = $ratio->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio_f32_u($ratioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function dbFromAmplitudeRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_amplitude_ratio_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio_u`. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatioU(Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $ratioC = $ffi->new('rm_measured');
        $ratioC->value = $ratio->value;
        $ratioC->std_dev = $ratio->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio_u($ratioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatioPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatioF32U(Measured $ratio): MeasuredResult
    {
        $ffi = Native::ffi();
        $ratioC = $ffi->new('rm_measured_f32');
        $ratioC->value = $ratio->value;
        $ratioC->std_dev = $ratio->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio_f32_u($ratioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_db_from_power_ratio_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function dbFromPowerRatioF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_db_from_power_ratio_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db_u`. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDbU(Measured $level): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db_u($levelC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDbPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDbF32U(Measured $level): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured_f32');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db_f32_u($levelC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_power_ratio_from_db_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function powerRatioFromDbF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_power_ratio_from_db_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_allowed_duration_u`. @throws AcousticsException when the library rejects an input */
    public static function allowedDurationU(Measured $level, Measured $criterionLevel, Measured $criterionDuration, Measured $exchangeRate): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $criterionLevelC = $ffi->new('rm_measured');
        $criterionLevelC->value = $criterionLevel->value;
        $criterionLevelC->std_dev = $criterionLevel->stdDev;
        $criterionDurationC = $ffi->new('rm_measured');
        $criterionDurationC->value = $criterionDuration->value;
        $criterionDurationC->std_dev = $criterionDuration->stdDev;
        $exchangeRateC = $ffi->new('rm_measured');
        $exchangeRateC->value = $exchangeRate->value;
        $exchangeRateC->std_dev = $exchangeRate->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration_u($levelC, $criterionLevelC, $criterionDurationC, $exchangeRateC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_allowed_duration_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function allowedDurationPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_allowed_duration_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function allowedDurationF32U(Measured $level, Measured $criterionLevel, Measured $criterionDuration, Measured $exchangeRate): MeasuredResult
    {
        $ffi = Native::ffi();
        $levelC = $ffi->new('rm_measured_f32');
        $levelC->value = $level->value;
        $levelC->std_dev = $level->stdDev;
        $criterionLevelC = $ffi->new('rm_measured_f32');
        $criterionLevelC->value = $criterionLevel->value;
        $criterionLevelC->std_dev = $criterionLevel->stdDev;
        $criterionDurationC = $ffi->new('rm_measured_f32');
        $criterionDurationC->value = $criterionDuration->value;
        $criterionDurationC->std_dev = $criterionDuration->stdDev;
        $exchangeRateC = $ffi->new('rm_measured_f32');
        $exchangeRateC->value = $exchangeRate->value;
        $exchangeRateC->std_dev = $exchangeRate->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration_f32_u($levelC, $criterionLevelC, $criterionDurationC, $exchangeRateC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_allowed_duration_f32_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function allowedDurationF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_allowed_duration_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_dose_to_twa_u`. @throws AcousticsException when the library rejects an input */
    public static function doseToTwaU(Measured $dose, Measured $criterionLevel, Measured $exchangeRate): MeasuredResult
    {
        $ffi = Native::ffi();
        $doseC = $ffi->new('rm_measured');
        $doseC->value = $dose->value;
        $doseC->std_dev = $dose->stdDev;
        $criterionLevelC = $ffi->new('rm_measured');
        $criterionLevelC->value = $criterionLevel->value;
        $criterionLevelC->std_dev = $criterionLevel->stdDev;
        $exchangeRateC = $ffi->new('rm_measured');
        $exchangeRateC->value = $exchangeRate->value;
        $exchangeRateC->std_dev = $exchangeRate->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa_u($doseC, $criterionLevelC, $exchangeRateC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_dose_to_twa_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function doseToTwaPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_dose_to_twa_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function doseToTwaF32U(Measured $dose, Measured $criterionLevel, Measured $exchangeRate): MeasuredResult
    {
        $ffi = Native::ffi();
        $doseC = $ffi->new('rm_measured_f32');
        $doseC->value = $dose->value;
        $doseC->std_dev = $dose->stdDev;
        $criterionLevelC = $ffi->new('rm_measured_f32');
        $criterionLevelC->value = $criterionLevel->value;
        $criterionLevelC->std_dev = $criterionLevel->stdDev;
        $exchangeRateC = $ffi->new('rm_measured_f32');
        $exchangeRateC->value = $exchangeRate->value;
        $exchangeRateC->std_dev = $exchangeRate->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa_f32_u($doseC, $criterionLevelC, $exchangeRateC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_dose_to_twa_f32_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function doseToTwaF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_dose_to_twa_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq_u`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeqU(Measured $leq, Measured $duration): MeasuredResult
    {
        $ffi = Native::ffi();
        $leqC = $ffi->new('rm_measured');
        $leqC->value = $leq->value;
        $leqC->std_dev = $leq->stdDev;
        $durationC = $ffi->new('rm_measured');
        $durationC->value = $duration->value;
        $durationC->std_dev = $duration->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq_u($leqC, $durationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeqPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeqF32U(Measured $leq, Measured $duration): MeasuredResult
    {
        $ffi = Native::ffi();
        $leqC = $ffi->new('rm_measured_f32');
        $leqC->value = $leq->value;
        $leqC->std_dev = $leq->stdDev;
        $durationC = $ffi->new('rm_measured_f32');
        $durationC->value = $duration->value;
        $durationC->std_dev = $duration->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq_f32_u($leqC, $durationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_exposure_level_from_leq_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function exposureLevelFromLeqF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_exposure_level_from_leq_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_critical_frequency_u`. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequencyU(Measured $speed, Measured $thickness, Measured $youngModulus, Measured $density, Measured $poissonRatio): MeasuredResult
    {
        $ffi = Native::ffi();
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $thicknessC = $ffi->new('rm_measured');
        $thicknessC->value = $thickness->value;
        $thicknessC->std_dev = $thickness->stdDev;
        $youngModulusC = $ffi->new('rm_measured');
        $youngModulusC->value = $youngModulus->value;
        $youngModulusC->std_dev = $youngModulus->stdDev;
        $densityC = $ffi->new('rm_measured');
        $densityC->value = $density->value;
        $densityC->std_dev = $density->stdDev;
        $poissonRatioC = $ffi->new('rm_measured');
        $poissonRatioC->value = $poissonRatio->value;
        $poissonRatioC->std_dev = $poissonRatio->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency_u($speedC, $thicknessC, $youngModulusC, $densityC, $poissonRatioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_critical_frequency_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequencyPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_critical_frequency_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequencyF32U(Measured $speed, Measured $thickness, Measured $youngModulus, Measured $density, Measured $poissonRatio): MeasuredResult
    {
        $ffi = Native::ffi();
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $thicknessC = $ffi->new('rm_measured_f32');
        $thicknessC->value = $thickness->value;
        $thicknessC->std_dev = $thickness->stdDev;
        $youngModulusC = $ffi->new('rm_measured_f32');
        $youngModulusC->value = $youngModulus->value;
        $youngModulusC->std_dev = $youngModulus->stdDev;
        $densityC = $ffi->new('rm_measured_f32');
        $densityC->value = $density->value;
        $densityC->std_dev = $density->stdDev;
        $poissonRatioC = $ffi->new('rm_measured_f32');
        $poissonRatioC->value = $poissonRatio->value;
        $poissonRatioC->std_dev = $poissonRatio->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency_f32_u($speedC, $thicknessC, $youngModulusC, $densityC, $poissonRatioC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_critical_frequency_f32_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function criticalFrequencyF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_frequency_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse_u`. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffuseU(Measured $surfaceMass, Measured $frequency, Measured $impedance, Measured $limitAngle): MeasuredResult
    {
        $ffi = Native::ffi();
        $surfaceMassC = $ffi->new('rm_measured');
        $surfaceMassC->value = $surfaceMass->value;
        $surfaceMassC->std_dev = $surfaceMass->stdDev;
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $impedanceC = $ffi->new('rm_measured');
        $impedanceC->value = $impedance->value;
        $impedanceC->std_dev = $impedance->stdDev;
        $limitAngleC = $ffi->new('rm_measured');
        $limitAngleC->value = $limitAngle->value;
        $limitAngleC->std_dev = $limitAngle->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse_u($surfaceMassC, $frequencyC, $impedanceC, $limitAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffusePropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffuseF32U(Measured $surfaceMass, Measured $frequency, Measured $impedance, Measured $limitAngle): MeasuredResult
    {
        $ffi = Native::ffi();
        $surfaceMassC = $ffi->new('rm_measured_f32');
        $surfaceMassC->value = $surfaceMass->value;
        $surfaceMassC->std_dev = $surfaceMass->stdDev;
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $impedanceC = $ffi->new('rm_measured_f32');
        $impedanceC->value = $impedance->value;
        $impedanceC->std_dev = $impedance->stdDev;
        $limitAngleC = $ffi->new('rm_measured_f32');
        $limitAngleC->value = $limitAngle->value;
        $limitAngleC->std_dev = $limitAngle->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse_f32_u($surfaceMassC, $frequencyC, $impedanceC, $limitAngleC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mass_law_diffuse_f32_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function massLawDiffuseF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_diffuse_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mass_law_normal_u`. @throws AcousticsException when the library rejects an input */
    public static function massLawNormalU(Measured $surfaceMass, Measured $frequency, Measured $impedance): MeasuredResult
    {
        $ffi = Native::ffi();
        $surfaceMassC = $ffi->new('rm_measured');
        $surfaceMassC->value = $surfaceMass->value;
        $surfaceMassC->std_dev = $surfaceMass->stdDev;
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $impedanceC = $ffi->new('rm_measured');
        $impedanceC->value = $impedance->value;
        $impedanceC->std_dev = $impedance->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal_u($surfaceMassC, $frequencyC, $impedanceC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mass_law_normal_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function massLawNormalPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mass_law_normal_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function massLawNormalF32U(Measured $surfaceMass, Measured $frequency, Measured $impedance): MeasuredResult
    {
        $ffi = Native::ffi();
        $surfaceMassC = $ffi->new('rm_measured_f32');
        $surfaceMassC->value = $surfaceMass->value;
        $surfaceMassC->std_dev = $surfaceMass->stdDev;
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $impedanceC = $ffi->new('rm_measured_f32');
        $impedanceC->value = $impedance->value;
        $impedanceC->std_dev = $impedance->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal_f32_u($surfaceMassC, $frequencyC, $impedanceC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mass_law_normal_f32_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function massLawNormalF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mass_law_normal_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_critical_distance_u`. @throws AcousticsException when the library rejects an input */
    public static function criticalDistanceU(Measured $directivity, Measured $roomConstant): MeasuredResult
    {
        $ffi = Native::ffi();
        $directivityC = $ffi->new('rm_measured');
        $directivityC->value = $directivity->value;
        $directivityC->std_dev = $directivity->stdDev;
        $roomConstantC = $ffi->new('rm_measured');
        $roomConstantC->value = $roomConstant->value;
        $roomConstantC->std_dev = $roomConstant->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance_u($directivityC, $roomConstantC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_critical_distance_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function criticalDistancePropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_critical_distance_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function criticalDistanceF32U(Measured $directivity, Measured $roomConstant): MeasuredResult
    {
        $ffi = Native::ffi();
        $directivityC = $ffi->new('rm_measured_f32');
        $directivityC->value = $directivity->value;
        $directivityC->std_dev = $directivity->stdDev;
        $roomConstantC = $ffi->new('rm_measured_f32');
        $roomConstantC->value = $roomConstant->value;
        $roomConstantC->std_dev = $roomConstant->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance_f32_u($directivityC, $roomConstantC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_critical_distance_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function criticalDistanceF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_critical_distance_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level_u`. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevelU(Measured $powerLevel, Measured $directivity, Measured $distance, Measured $roomConstant): MeasuredResult
    {
        $ffi = Native::ffi();
        $powerLevelC = $ffi->new('rm_measured');
        $powerLevelC->value = $powerLevel->value;
        $powerLevelC->std_dev = $powerLevel->stdDev;
        $directivityC = $ffi->new('rm_measured');
        $directivityC->value = $directivity->value;
        $directivityC->std_dev = $directivity->stdDev;
        $distanceC = $ffi->new('rm_measured');
        $distanceC->value = $distance->value;
        $distanceC->std_dev = $distance->stdDev;
        $roomConstantC = $ffi->new('rm_measured');
        $roomConstantC->value = $roomConstant->value;
        $roomConstantC->std_dev = $roomConstant->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level_u($powerLevelC, $directivityC, $distanceC, $roomConstantC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevelPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevelF32U(Measured $powerLevel, Measured $directivity, Measured $distance, Measured $roomConstant): MeasuredResult
    {
        $ffi = Native::ffi();
        $powerLevelC = $ffi->new('rm_measured_f32');
        $powerLevelC->value = $powerLevel->value;
        $powerLevelC->std_dev = $powerLevel->stdDev;
        $directivityC = $ffi->new('rm_measured_f32');
        $directivityC->value = $directivity->value;
        $directivityC->std_dev = $directivity->stdDev;
        $distanceC = $ffi->new('rm_measured_f32');
        $distanceC->value = $distance->value;
        $distanceC->std_dev = $distance->stdDev;
        $roomConstantC = $ffi->new('rm_measured_f32');
        $roomConstantC->value = $roomConstant->value;
        $roomConstantC->std_dev = $roomConstant->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level_f32_u($powerLevelC, $directivityC, $distanceC, $roomConstantC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_direct_reverberant_level_f32_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function directReverberantLevelF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_direct_reverberant_level_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient_u`. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficientU(Measured $volume, Measured $surfaceArea, Measured $reverberationTime, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $surfaceAreaC = $ffi->new('rm_measured');
        $surfaceAreaC->value = $surfaceArea->value;
        $surfaceAreaC->std_dev = $surfaceArea->stdDev;
        $reverberationTimeC = $ffi->new('rm_measured');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient_u($volumeC, $surfaceAreaC, $reverberationTimeC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficientPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficientF32U(Measured $volume, Measured $surfaceArea, Measured $reverberationTime, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $surfaceAreaC = $ffi->new('rm_measured_f32');
        $surfaceAreaC->value = $surfaceArea->value;
        $surfaceAreaC->std_dev = $surfaceArea->stdDev;
        $reverberationTimeC = $ffi->new('rm_measured_f32');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured_f32');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient_f32_u($volumeC, $surfaceAreaC, $reverberationTimeC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_eyring_mean_coefficient_f32_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function eyringMeanCoefficientF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_mean_coefficient_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time_u`. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTimeU(Measured $volume, Measured $surfaceArea, Measured $meanCoefficient, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $surfaceAreaC = $ffi->new('rm_measured');
        $surfaceAreaC->value = $surfaceArea->value;
        $surfaceAreaC->std_dev = $surfaceArea->stdDev;
        $meanCoefficientC = $ffi->new('rm_measured');
        $meanCoefficientC->value = $meanCoefficient->value;
        $meanCoefficientC->std_dev = $meanCoefficient->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time_u($volumeC, $surfaceAreaC, $meanCoefficientC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTimePropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTimeF32U(Measured $volume, Measured $surfaceArea, Measured $meanCoefficient, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $surfaceAreaC = $ffi->new('rm_measured_f32');
        $surfaceAreaC->value = $surfaceArea->value;
        $surfaceAreaC->std_dev = $surfaceArea->stdDev;
        $meanCoefficientC = $ffi->new('rm_measured_f32');
        $meanCoefficientC->value = $meanCoefficient->value;
        $meanCoefficientC->std_dev = $meanCoefficient->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured_f32');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time_f32_u($volumeC, $surfaceAreaC, $meanCoefficientC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_eyring_reverberation_time_f32_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function eyringReverberationTimeF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_eyring_reverberation_time_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mean_free_path_u`. @throws AcousticsException when the library rejects an input */
    public static function meanFreePathU(Measured $volume, Measured $area): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path_u($volumeC, $areaC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mean_free_path_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function meanFreePathPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mean_free_path_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function meanFreePathF32U(Measured $volume, Measured $area): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured_f32');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path_f32_u($volumeC, $areaC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mean_free_path_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function meanFreePathF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mean_free_path_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_modal_density_u`. @throws AcousticsException when the library rejects an input */
    public static function modalDensityU(Measured $volume, Measured $area, Measured $edgeLength, Measured $frequency, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $edgeLengthC = $ffi->new('rm_measured');
        $edgeLengthC->value = $edgeLength->value;
        $edgeLengthC->std_dev = $edgeLength->stdDev;
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density_u($volumeC, $areaC, $edgeLengthC, $frequencyC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_modal_density_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function modalDensityPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_modal_density_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function modalDensityF32U(Measured $volume, Measured $area, Measured $edgeLength, Measured $frequency, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured_f32');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $edgeLengthC = $ffi->new('rm_measured_f32');
        $edgeLengthC->value = $edgeLength->value;
        $edgeLengthC->std_dev = $edgeLength->stdDev;
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density_f32_u($volumeC, $areaC, $edgeLengthC, $frequencyC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_modal_density_f32_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function modalDensityF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_modal_density_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mode_count_u`. @throws AcousticsException when the library rejects an input */
    public static function modeCountU(Measured $volume, Measured $area, Measured $edgeLength, Measured $frequency, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $edgeLengthC = $ffi->new('rm_measured');
        $edgeLengthC->value = $edgeLength->value;
        $edgeLengthC->std_dev = $edgeLength->stdDev;
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count_u($volumeC, $areaC, $edgeLengthC, $frequencyC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mode_count_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function modeCountPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_mode_count_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function modeCountF32U(Measured $volume, Measured $area, Measured $edgeLength, Measured $frequency, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $areaC = $ffi->new('rm_measured_f32');
        $areaC->value = $area->value;
        $areaC->std_dev = $area->stdDev;
        $edgeLengthC = $ffi->new('rm_measured_f32');
        $edgeLengthC->value = $edgeLength->value;
        $edgeLengthC->std_dev = $edgeLength->stdDev;
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count_f32_u($volumeC, $areaC, $edgeLengthC, $frequencyC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_mode_count_f32_propagate`. Takes 5 values. @throws AcousticsException when the library rejects an input */
    public static function modeCountF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 5;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_mode_count_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_room_constant_u`. @throws AcousticsException when the library rejects an input */
    public static function roomConstantU(Measured $absorptionArea, Measured $meanCoefficient): MeasuredResult
    {
        $ffi = Native::ffi();
        $absorptionAreaC = $ffi->new('rm_measured');
        $absorptionAreaC->value = $absorptionArea->value;
        $absorptionAreaC->std_dev = $absorptionArea->stdDev;
        $meanCoefficientC = $ffi->new('rm_measured');
        $meanCoefficientC->value = $meanCoefficient->value;
        $meanCoefficientC->std_dev = $meanCoefficient->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant_u($absorptionAreaC, $meanCoefficientC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_room_constant_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function roomConstantPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_room_constant_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function roomConstantF32U(Measured $absorptionArea, Measured $meanCoefficient): MeasuredResult
    {
        $ffi = Native::ffi();
        $absorptionAreaC = $ffi->new('rm_measured_f32');
        $absorptionAreaC->value = $absorptionArea->value;
        $absorptionAreaC->std_dev = $absorptionArea->stdDev;
        $meanCoefficientC = $ffi->new('rm_measured_f32');
        $meanCoefficientC->value = $meanCoefficient->value;
        $meanCoefficientC->std_dev = $meanCoefficient->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant_f32_u($absorptionAreaC, $meanCoefficientC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_room_constant_f32_propagate`. Takes 2 values. @throws AcousticsException when the library rejects an input */
    public static function roomConstantF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 2;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_room_constant_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area_u`. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionAreaU(Measured $volume, Measured $reverberationTime, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $reverberationTimeC = $ffi->new('rm_measured');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area_u($volumeC, $reverberationTimeC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionAreaPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionAreaF32U(Measured $volume, Measured $reverberationTime, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $reverberationTimeC = $ffi->new('rm_measured_f32');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured_f32');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area_f32_u($volumeC, $reverberationTimeC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_sabine_absorption_area_f32_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function sabineAbsorptionAreaF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_absorption_area_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time_u`. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTimeU(Measured $volume, Measured $absorptionArea, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $absorptionAreaC = $ffi->new('rm_measured');
        $absorptionAreaC->value = $absorptionArea->value;
        $absorptionAreaC->std_dev = $absorptionArea->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time_u($volumeC, $absorptionAreaC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTimePropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTimeF32U(Measured $volume, Measured $absorptionArea, Measured $speed, Measured $attenuation): MeasuredResult
    {
        $ffi = Native::ffi();
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $absorptionAreaC = $ffi->new('rm_measured_f32');
        $absorptionAreaC->value = $absorptionArea->value;
        $absorptionAreaC->std_dev = $absorptionArea->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $attenuationC = $ffi->new('rm_measured_f32');
        $attenuationC->value = $attenuation->value;
        $attenuationC->std_dev = $attenuation->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time_f32_u($volumeC, $absorptionAreaC, $speedC, $attenuationC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_sabine_reverberation_time_f32_propagate`. Takes 4 values. @throws AcousticsException when the library rejects an input */
    public static function sabineReverberationTimeF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 4;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_sabine_reverberation_time_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency_u`. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequencyU(Measured $reverberationTime, Measured $volume, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $reverberationTimeC = $ffi->new('rm_measured');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $volumeC = $ffi->new('rm_measured');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $speedC = $ffi->new('rm_measured');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency_u($reverberationTimeC, $volumeC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequencyPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequencyF32U(Measured $reverberationTime, Measured $volume, Measured $speed): MeasuredResult
    {
        $ffi = Native::ffi();
        $reverberationTimeC = $ffi->new('rm_measured_f32');
        $reverberationTimeC->value = $reverberationTime->value;
        $reverberationTimeC->std_dev = $reverberationTime->stdDev;
        $volumeC = $ffi->new('rm_measured_f32');
        $volumeC->value = $volume->value;
        $volumeC->std_dev = $volume->stdDev;
        $speedC = $ffi->new('rm_measured_f32');
        $speedC->value = $speed->value;
        $speedC->std_dev = $speed->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency_f32_u($reverberationTimeC, $volumeC, $speedC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_schroeder_frequency_f32_propagate`. Takes 3 values. @throws AcousticsException when the library rejects an input */
    public static function schroederFrequencyF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 3;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_schroeder_frequency_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_a_weighting_u`. @throws AcousticsException when the library rejects an input */
    public static function aWeightingU(Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting_u($frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_a_weighting_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function aWeightingPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_a_weighting_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function aWeightingF32U(Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting_f32_u($frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_a_weighting_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function aWeightingF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_a_weighting_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_c_weighting_u`. @throws AcousticsException when the library rejects an input */
    public static function cWeightingU(Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting_u($frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_c_weighting_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function cWeightingPropagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_c_weighting_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function cWeightingF32U(Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting_f32_u($frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_c_weighting_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function cWeightingF32Propagate(array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_c_weighting_f32_propagate($valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_frequency_weighting_u`. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeightingU(int $weighting, Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting_u($weighting, $frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_frequency_weighting_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeightingPropagate(int $weighting, array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'double', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'double', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'double', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out');
        $grad = $ffi->new('double[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting_propagate($weighting, $valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_frequency_weighting_f32_u`. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeightingF32U(int $weighting, Measured $frequency): MeasuredResult
    {
        $ffi = Native::ffi();
        $frequencyC = $ffi->new('rm_measured_f32');
        $frequencyC->value = $frequency->value;
        $frequencyC->std_dev = $frequency->stdDev;
        $out = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting_f32_u($weighting, $frequencyC, FFI::addr($out), FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note);
    }

    /** Calls the C function `rm_acoustics_frequency_weighting_f32_propagate`. Takes 1 values. @throws AcousticsException when the library rejects an input */
    public static function frequencyWeightingF32Propagate(int $weighting, array $values, array $stdDevs, ?array $correlation = null): MeasuredResult
    {
        $ffi = Native::ffi();
        $n = 1;
        Native::expect($values, $n, 'values');
        $valuesC = Native::array($ffi, 'float', $values);
        Native::expect($stdDevs, $n, 'std_devs');
        $stdDevsC = Native::array($ffi, 'float', $stdDevs);
        $correlationC = $correlation === null ? null : Native::array($ffi, 'float', Native::flat($correlation, $n));
        $out = $ffi->new('rm_measured_out_f32');
        $grad = $ffi->new('float[' . $n . ']');
        $detail = $ffi->new('rm_acoustics_error_detail');
        $status = $ffi->rm_acoustics_frequency_weighting_f32_propagate($weighting, $valuesC, $stdDevsC, $correlationC, FFI::addr($out), $grad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MeasuredResult($out->value, $out->std_dev, $out->note, Native::read($grad, $n));
    }

    /** Calls the C function `rm_acoustics_note_text`. */
    public static function noteText(int $note): string
    {
        $r = Native::ffi()->rm_acoustics_note_text($note);
        return is_string($r) ? $r : FFI::string($r);
    }
}
