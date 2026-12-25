<?php

declare(strict_types=1);

// Errors: an input that the library rejects gives an AcousticsException with the kind and the fields,
// and the process goes on.

require __DIR__ . '/common.php';

use RiceMath\Acoustics\Acoustics;
use RiceMath\Acoustics\AcousticsException;
use RiceMath\Acoustics\ErrorKind;
use RiceMath\Acoustics\Measured;

function caught(callable $call): AcousticsException
{
    try {
        $call();
    } catch (AcousticsException $error) {
        return $error;
    }
    fail('no exception');
}

$empty = caught(static fn () => Acoustics::dbSum([]));
check($empty->kind === ErrorKind::InvalidInput, 'kind of an empty list');
check($empty->field === 'levels', 'field of an empty list: ' . $empty->field);
check($empty->position === 0, 'position of an empty list');
check($empty->getCode() === 1 + 256, 'code of an empty list');
check($empty->reason !== '', 'reason of an empty list');

$spread = caught(static fn () => Acoustics::airDensityU(new Measured(293.15, -1.0), new Measured(101325.0, 1.0)));
check($spread->kind === ErrorKind::BadStdDev, 'kind of a negative standard deviation');
check($spread->position === 0, 'position of a negative standard deviation');

$length = caught(static fn () => Acoustics::airDensityPropagate([293.15], [0.5]));
check($length->kind === ErrorKind::InvalidInput && $length->field === 'values', 'wrong length of a list');

$set = caught(static fn () => Acoustics::absorptionArea([1.0, 2.0], [0.5]));
check($set->kind === ErrorKind::InvalidInput, 'lengths that differ');
check($set->field === 'coefficients' && $set->position === 2, 'field and position of differing lengths');
check($set->getCode() === 1 + 256 * 3, 'code of differing lengths');

$note = Acoustics::airDensityU(new Measured(293.15, 0.5), new Measured(101325.0, 100.0));
check($note->noteText() === '' && $note->noteKind() === 0, 'a result without a note');
check(Acoustics::noteText(1) !== '', 'text of a note');
check(Acoustics::errorKindName(257) === 'invalid_input', 'name of an error kind');

// The process goes on after an error.
check(abs(Acoustics::dbSum([60.0, 60.0]) - 63.0103) < 1e-4, 'a call after an error');
echo "PHP errors: kinds, fields and a call after an error are right\n";
