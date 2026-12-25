<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

use FFI;
use FFI\CData;

/** Loads the C library and moves data in and out of it. */
final class Native
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** The file names that the system search tries. */
    private static function names(): array
    {
        return ['libricemath_acoustics_capi.so', 'libricemath_acoustics_capi.dylib', 'ricemath_acoustics_capi.dll'];
    }

    /** The loaded library. Order: RICEMATH_ACOUSTICS_LIB, then php/lib/, then the system search. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $header = file_get_contents(__DIR__ . '/declarations.h');
        if ($header === false) {
            throw new AcousticsException('Cannot read ' . __DIR__ . '/declarations.h');
        }
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_ACOUSTICS_LIB');
        if ($env !== false && $env !== '') {
            $candidates[] = $env;
        }
        foreach (self::names() as $name) {
            $candidates[] = dirname(__DIR__) . '/lib/' . $name;
        }
        foreach (self::names() as $name) {
            $candidates[] = $name;
        }
        foreach ($candidates as $path) {
            try {
                self::$ffi = FFI::cdef($header, $path);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new AcousticsException(
            'Cannot load the ricemath acoustics C library. Tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_ACOUSTICS_LIB to the path of the library.'
        );
    }

    /** Make a C array from a PHP array. */
    public static function array(FFI $ffi, string $type, array $values): CData
    {
        $count = count($values);
        $data = $ffi->new($type . '[' . max(1, $count) . ']');
        $i = 0;
        foreach ($values as $value) {
            $data[$i++] = is_int($value) || is_float($value) ? $value : (float) $value;
        }
        return $data;
    }

    /** Read a PHP list from a C array. */
    public static function read(CData $data, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = $data[$i];
        }
        return $out;
    }

    /** Fail when a list has the wrong length. */
    public static function expect(array $values, int $count, string $name): void
    {
        if (count($values) !== $count) {
            throw new AcousticsException(
                "The list $name needs $count numbers, not " . count($values),
                ErrorKind::InvalidInput,
                $name,
                'wrong length',
                code: ErrorKind::InvalidInput->value,
            );
        }
    }

    /** A flat list from a matrix (a list of rows) or from a flat list; it needs n * n numbers. */
    public static function flat(array $matrix, int $n): array
    {
        $flat = [];
        foreach ($matrix as $row) {
            if (is_array($row)) {
                array_push($flat, ...$row);
            } else {
                $flat[] = $row;
            }
        }
        self::expect($flat, $n * $n, 'correlation');
        return $flat;
    }

    /** Turn a C status and detail into an exception. */
    public static function check(int $status, CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $code = $detail->code !== 0 ? $detail->code : $status;
        $kind = ErrorKind::tryFrom($code & 0xFF);
        $position = ($code >> 8) - 1;
        $field = FFI::string(FFI::addr($detail->field[0]));
        $reason = FFI::string(FFI::addr($detail->reason[0]));
        throw new AcousticsException(
            sprintf('%s: %s (field %s, code %d)', $kind?->name ?? 'Unknown', $reason, $field === '' ? '-' : $field, $code),
            $kind,
            $field,
            $reason,
            $position,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
            $code,
        );
    }
}
