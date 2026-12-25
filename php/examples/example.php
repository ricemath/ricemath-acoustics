<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\Acoustics\Acoustics;
use RiceMath\Acoustics\AcousticsException;
use RiceMath\Acoustics\Measured;

// Two sources of 60 dB together.
printf("Sum of 60 dB and 60 dB: %.3f dB\n", Acoustics::dbSum([60.0, 60.0]));

// Air density, with a standard deviation for the inputs.
$density = Acoustics::airDensityU(new Measured(293.15, 0.5), new Measured(101325.0, 100.0));
printf("Air density: %.4f kg/m^3, standard deviation %.4f, note %d\n", $density->value, $density->stdDev, $density->note);

// An input that the library rejects.
try {
    Acoustics::dbSum([]);
} catch (AcousticsException $error) {
    printf("Error: %s, field %s, input %d\n", $error->kind->name, $error->field, $error->position);
}
