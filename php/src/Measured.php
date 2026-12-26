<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

/** A value with a standard deviation. Use a standard deviation of zero for an exact value. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}
