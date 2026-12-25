<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

/**
 * A result with a standard deviation and a note.
 *
 * `note` is 0 when there is nothing to report. Read it also when the call did not fail:
 * `noteKind()` is 1 (near a limit: the result is complete) or 2 (unavailable: value and
 * standard deviation are NaN). `noteInput()` is the zero-based position of the input, or null.
 * `grad` holds the partial derivatives for the propagate functions, and is empty otherwise.
 */
final readonly class MeasuredResult
{
    /** @param array<int, float> $grad */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $grad = [],
    ) {
    }

    /** The kind of the note: 0 none, 1 near limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 0xFF;
    }

    /** The zero-based position of the input that the note names, or null. */
    public function noteInput(): ?int
    {
        $part = $this->note >> 8;
        return $part === 0 ? null : $part - 1;
    }

    /** The text of the note, or an empty string when there is none. */
    public function noteText(): string
    {
        return $this->note === 0 ? '' : Acoustics::noteText($this->note);
    }
}
