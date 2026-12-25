<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

/**
 * An error of the C library, or of the loader.
 *
 * The fields are those of the C error detail. `code` is the full code (kind + 256 * (position + 1)).
 * `kind` is null when the library did not give a kind (for example a loader error).
 */
final class AcousticsException extends \RuntimeException
{
    /**
     * @param int $set bits that mark the valid fields: 1 expected, 2 found, 4 index,
     *                 8 expectedValue, 16 foundValue
     */
    public function __construct(
        string $message,
        public readonly ?ErrorKind $kind = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $position = -1,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        int $code = 0,
    ) {
        parent::__construct($message, $code);
    }
}
