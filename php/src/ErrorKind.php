<?php

declare(strict_types=1);

namespace RiceMath\Acoustics;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 16;
    case BadCorrelation = 17;
    case AllUnavailable = 18;
}
