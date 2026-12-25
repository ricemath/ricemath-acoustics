<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

/** The lower edge, the centre and the upper edge of a frequency band, in Hz. */
final readonly class Band
{
    public function __construct(public float $lower, public float $centre, public float $upper)
    {
    }
}
