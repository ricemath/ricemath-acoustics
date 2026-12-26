<?php

declare(strict_types=1);

// Replay: run the rows of fixture_results.tsv (the rows that the Java replay uses) through the PHP package.
// Results must have the same bits as the expected values (the tolerance of the Java replay).
// Usage: php replay.php path/to/fixture_results.tsv

require __DIR__ . '/common.php';

use RiceMath\Acoustics\Acoustics;
use RiceMath\Acoustics\AcousticsException;
use RiceMath\Acoustics\Band;

// The argument layout of each function: the order of the numbers in a row.
const LAYOUT = [
    'db_from_power_ratio' => 'ratio',
    'db_from_amplitude_ratio' => 'ratio',
    'power_ratio_from_db' => 'level',
    'amplitude_ratio_from_db' => 'level',
    'db_sum' => 'levels[]',
    'db_mean' => 'levels[]',
    'db_difference' => 'total background',
    'speed_of_sound_air' => 'temperature',
    'air_density' => 'temperature pressure',
    'characteristic_impedance_air' => 'temperature pressure',
    'wavelength' => 'speed frequency',
    'mass_law_normal' => 'surface_mass frequency impedance',
    'mass_law_diffuse' => 'surface_mass frequency impedance limit_angle',
    'critical_frequency' => 'speed thickness young_modulus density poisson_ratio',
    'exact_centre_frequency' => 'fraction index',
    'band_edges' => 'fraction index',
    'band_index' => 'fraction frequency',
    'a_weighting' => 'frequency',
    'c_weighting' => 'frequency',
    'frequency_weighting' => 'weighting frequency',
    'equivalent_level' => 'reference pressures[]',
    'exposure_level' => 'sample_rate reference pressures[]',
    'exposure_level_from_leq' => 'leq duration',
    'exceedance_level' => 'percent levels[]',
    'absorption_area' => '^ areas[] coefficients[]',
    'mean_absorption_coefficient' => '^ areas[] coefficients[]',
    'sabine_reverberation_time' => 'volume absorption_area speed attenuation',
    'eyring_reverberation_time' => 'volume surface_area mean_coefficient speed attenuation',
    'millington_reverberation_time' => 'volume speed attenuation ^ areas[] coefficients[]',
    'schroeder_decay' => 'impulse[]',
    'decay_time' => 'sample_rate range impulse[]',
    'decay_time_between' => 'sample_rate start_db end_db impulse[]',
    'clarity' => 'sample_rate early_time impulse[]',
    'definition' => 'sample_rate early_time impulse[]',
    'centre_time' => 'sample_rate impulse[]',
    'molar_mass_humid_air' => 'vapour_fraction',
    'heat_capacity_ratio_humid_air' => 'vapour_fraction',
    'speed_of_sound_humid_air' => 'temperature vapour_fraction',
    'humid_air_density' => 'temperature pressure vapour_fraction',
    'band_filter' => 'fraction index order sample_rate',
    'exponential_mean_squares' => 'sample_rate time_constant pressures[]',
    'max_time_weighted_level' => 'sample_rate time_constant reference pressures[]',
    'peak_level' => 'reference pressures[]',
    'daily_exposure_level' => 'reference_duration ^ levels[] durations[]',
    'noise_dose' => 'criterion_level criterion_duration exchange_rate threshold ^ levels[] durations[]',
    'allowed_duration' => 'level criterion_level criterion_duration exchange_rate',
    'dose_to_twa' => 'dose criterion_level exchange_rate',
    'sabine_absorption_area' => 'volume reverberation_time speed attenuation',
    'eyring_mean_coefficient' => 'volume surface_area reverberation_time speed attenuation',
    'room_constant' => 'absorption_area mean_coefficient',
    'critical_distance' => 'directivity room_constant',
    'direct_reverberant_level' => 'power_level directivity distance room_constant',
    'schroeder_frequency' => 'reverberation_time volume speed',
    'rectangular_mode_frequency' => 'speed lengths:3 orders:3',
    'mode_count' => 'volume area edge_length frequency speed',
    'modal_density' => 'volume area edge_length frequency speed',
    'mean_free_path' => 'volume area',
    'fitzroy_reverberation_time' => 'volume speed areas:3 coefficients:3',
    'weighting_filter' => 'weighting sample_rate',
    'sos_response_db' => 'frequency sample_rate sos[]',
    'sos_filter' => 'sos/6 state[] input[]',
    'weighted_band_levels' => 'weighting fraction first_index band_levels[]',
    'weighted_total_level' => 'weighting fraction first_index band_levels[]',
];

function decode(string $value): array
{
    if ($value === '-') {
        return [];
    }
    $out = [];
    foreach (explode(',', $value) as $hex) {
        $out[] = unpack('E', hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
    }
    return $out;
}

function arguments(string $name, array $flat): array
{
    $result = [];
    $offset = 0;
    $count = null;
    foreach (explode(' ', LAYOUT[$name]) as $parameter) {
        if ($parameter === '^') {
            $count = (int) $flat[$offset++];
        } elseif ($parameter === 'sos/6') {
            $rows = (int) $flat[$offset++];
            $result['sos'] = array_slice($flat, $offset, $rows * 6);
            $offset += $rows * 6;
            $result['state'] = array_slice($flat, $offset, $rows * 2);
            $offset += $rows * 2;
            $result['input'] = array_slice($flat, $offset);
            break;
        } elseif (str_ends_with($parameter, '[]') || str_ends_with($parameter, ':3')) {
            $size = str_ends_with($parameter, ':3') ? 3 : ($count ?? count($flat) - $offset);
            $result[lcfirst(str_replace('_', '', ucwords(substr($parameter, 0, -2), '_')))]
                = array_slice($flat, $offset, $size);
            $offset += $size;
        } else {
            $result[lcfirst(str_replace('_', '', ucwords($parameter, '_')))] = $flat[$offset++];
        }
    }
    return $result;
}

function numbers(mixed $result): array
{
    if ($result instanceof Band) {
        return [$result->lower, $result->centre, $result->upper];
    }
    return is_array($result) ? array_map('floatval', $result) : [(float) $result];
}

function same(float $a, float $b): bool
{
    return (is_nan($a) && is_nan($b)) || pack('E', $a) === pack('E', $b);
}

$path = $argv[1] ?? '';
$lines = $path !== '' ? file($path, FILE_IGNORE_NEW_LINES) : false;
check($lines !== false, 'usage: php replay.php fixture_results.tsv');
$catalog = file_get_contents(root() . '/wasm/src/lib.rs');
check($catalog !== false, 'cannot read wasm/src/lib.rs');
$catalog = substr($catalog, (int) strpos($catalog, 'pub const FUNCTION_NAMES:'));
$catalog = substr($catalog, 0, (int) strpos($catalog, '];') + 2);
preg_match_all('~c"(\w+)"~', $catalog, $found);
$names = $found[1];
check(count($names) > 0, 'empty function catalog');

$covered = [];
$count = 0;
$end = false;
foreach ($lines as $line) {
    if (str_starts_with($line, "R\t") && !$end) {
        $row = explode("\t", $line);
        $single = $row[1] === 'f32';
        $name = $names[(int) $row[2]];
        $covered[$name . $row[1]] = true;
        $values = arguments($name, decode($row[4]));
        $capacity = isset($row[8]) && $row[8] !== '' ? array_map('intval', explode(',', $row[8])) : [];
        $size = match ($name) {
            'schroeder_decay' => count($values['impulse']),
            'exponential_mean_squares' => count($values['pressures']),
            'weighted_band_levels' => count($values['bandLevels']),
            'sos_filter' => count($values['input']),
            'band_filter' => 4,
            'weighting_filter' => 3,
            default => 0,
        };
        if ($capacity !== []) {
            $size = $capacity[0];
        }
        $values['outLen'] = $size;
        if ($name === 'band_filter' || $name === 'weighting_filter') {
            $values['sos'] = array_fill(0, $size * 6, 0.0);
        }
        if ($name === 'sos_filter' && count($capacity) > 1) {
            $values['state'] = array_pad(array_slice($values['state'], 0, $capacity[1] * 2), $capacity[1] * 2, 0.0);
        }
        $method = camel($name) . ($single ? 'F32' : '');
        $reflection = new ReflectionMethod(Acoustics::class, $method);
        $args = [];
        foreach ($reflection->getParameters() as $parameter) {
            $value = $values[$parameter->getName()] ?? null;
            if ($value === null && $parameter->getName() === 'scratch') {
                continue;
            }
            check($value !== null, "$name: no value for " . $parameter->getName());
            $type = (string) $parameter->getType();
            $args[$parameter->getName()] = $type === 'int' ? (int) $value : (is_array($value) ? $value : (float) $value);
        }
        $expectedStatus = (int) $row[6];
        $refs = [];
        foreach ($args as $key => $value) {
            $refs[$key] = &$args[$key];
        }
        try {
            $result = $reflection->invokeArgs(null, $refs);
        } catch (AcousticsException $failure) {
            if ($expectedStatus !== $failure->getCode() || $row[7] !== ($failure->field === '' ? '-' : $failure->field)) {
                fail("$name {$row[3]}: error detail mismatch: " . $failure->getMessage());
            }
            $count++;
            continue;
        }
        check($expectedStatus === 0, "Expected error: $name {$row[3]}");
        $actual = numbers($result);
        if ($name === 'band_filter' || $name === 'weighting_filter') {
            $actual = array_slice($args['sos'], 0, (int) $result * 6);
        }
        if ($name === 'sos_filter') {
            $actual = [...$actual, ...numbers($args['state'])];
        }
        $expected = decode($row[5]);
        check(count($actual) === count($expected), "Result size: $name {$row[3]}");
        foreach ($actual as $i => $number) {
            check(same($number, $expected[$i]), "$name {$row[1]} {$row[3]} slot $i: $number != $expected[$i]");
        }
        $count++;
    } elseif ($line === "END $count" && !$end && $count > 0) {
        $end = true;
    } else {
        fail("Malformed result row: $line");
    }
}
check($end, 'Missing END count');
check($count > 0, 'zero results compared');
foreach ($names as $name) {
    if ($name === 'decay_time') {
        continue; // withdrawn: always the no_value error, so the fixture has no row for it
    }
    foreach (['f32', 'f64'] as $precision) {
        check(isset($covered[$name . $precision]), "No replay: $name $precision");
    }
}
echo "PHP replay: $count results compared, both precisions, identical bits\n";
