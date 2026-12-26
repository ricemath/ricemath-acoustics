# Numbers with an uncertainty

Use this page when your input is a measurement with a spread, for example a temperature of 20 degrees plus or minus 0.5.
The library then gives the result and the spread of the result. You do not need this page to use the library.

## Without uncertainty nothing changes

The plain call stays as it is. It has the same name, the same arguments and the same result type. It gives the same bits and is no slower.
It has no new argument, and you install nothing more. Programs that use the plain call need no change.

## One type for all ricemath libraries

The `Measured` type is the shared type of the ricemath libraries (`ricemath_core::measured`, alias `num_core`); this library exports it again at `ricemath_acoustics::uncertain`. `Measured::from_fraction` gives an input with no uncertainty.

## When to use it

Use the uncertain call when you know how far each input can be wrong and you want to know how far the result can be wrong.
The method is first order: it uses the slope of the formula at the nominal values. It is good when the spread is small compared with the size of the change of the slope.

## What std_dev means

`std_dev` is the standard deviation of an input: about two thirds of repeated measurements fall within one `std_dev` of the nominal value.
It has the unit of the input. For a temperature it is a difference, so 0.5 means 0.5 K. A `std_dev` of 0 is an exact input.
If all inputs are exact, the `std_dev` of the result is 0. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.
The value of the uncertain result has the same bits as the plain result.

## The same call, plain and uncertain

The plain call, in Rust:

```rust
use ricemath_acoustics::{Error, speed_of_sound_air};
let speed = speed_of_sound_air(293.15_f64)?;
println!("{speed:.3} m/s");
Ok::<(), Error>(())
```

Prints:

```text
343.236 m/s
```

The uncertain call. Give one measured number (value, `std_dev`) for each input, in the order of the plain call:

```rust
use ricemath_acoustics::air::speed_of_sound_air_u;
use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::uncertain::UncertainError;
let temperature = Measured::new(293.15_f64, 0.5)?;
let speed = speed_of_sound_air_u(temperature)?;
println!("{:.3} m/s +/- {:.3} m/s", speed.value, speed.std_dev);
println!("warning: {:?}", speed.warning.map(|w| w.to_string()));
Ok::<(), UncertainError>(())
```

Prints:

```text
343.236 m/s +/- 0.293 m/s
warning: None
```

The value is the same as in the plain call. The result also has a `std_dev`, and a `warning` that is `None` here.

In JavaScript a measured number is a record `{ value, stdDev }`. The wrapper counts the inputs as independent.

```js
import { load } from '@ricemath/acoustics';

const m = await load();
const plain = m.f64.airDensity(293.15, 101325);
const r = m.f64.airDensity({ value: 293.15, stdDev: 0.5 }, { value: 101325, stdDev: 100 });
console.log(plain);
console.log(r.value, r.stdDev, r.gradient);
```

Perl and MATLAB also count the inputs as independent. The pages of the other languages show the same pair of calls:
[Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md),
[Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md),
[Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md),
[C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md),
[Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md),
[MATLAB](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md),
[Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) and
[C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md).

## A warning

A warning means that the nominal value plus or minus 2 `std_dev` of an input leaves its range.
You still get the full result. The warning is `near_limit` and it names the input. It is not an error. A nominal value outside the range is an error, as in the plain call.

```rust
use ricemath_acoustics::air::speed_of_sound_air_u;
use ricemath_acoustics::uncertain::Measured;
use ricemath_acoustics::uncertain::UncertainError;
let temperature = Measured::new(0.3_f64, 0.2)?;
let speed = speed_of_sound_air_u(temperature)?;
println!("{:.3} m/s +/- {:.3} m/s", speed.value, speed.std_dev);
println!("warning: {:?}", speed.warning.map(|w| w.to_string()));
Ok::<(), UncertainError>(())
```

Prints:

```text
10.980 m/s +/- 3.660 m/s
warning: Some("near_limit: temperature")
```

In Python the warning is a `NearLimitWarning`. In JavaScript the `warnings` list holds the text.

## Near a corner

Some formulas change form at one place. Near that place, within 2 `std_dev` of the nominal value, the slope on the two sides is different.
If the value does not step across the place, you get the result with a `near_limit` warning and the larger `std_dev` of the two sides.
Take this `std_dev` and not the smaller one.

## An output that is unavailable

If the value steps across the place, a `std_dev` would be wrong, so that output is unavailable and the call gives the reason.
The other outputs of the same call are normal. When a function has one output, or no output is left, the call gives an error.
Then move the nominal value away from the place, or use a smaller `std_dev`.

## Inputs that are correlated

By default the inputs are independent. If two inputs move together, for example two readings of one instrument, give a correlation matrix
in the languages that have it (Rust `_propagate`, Python, R, Go, Java, C#, Ada, Fortran). The variance is the sum over i and j of
`g[i] g[j] u[i] u[j] r[i][j]`, with `g` the slopes, `u` the standard deviations and `r` the correlation matrix.
Without a matrix, `r` is the identity.

## Which functions

[functions.md](../pages/functions.md) gives for each function the uncertain form, the limits that give a warning and the corners where an output is unavailable.
Functions that take arrays of samples take plain numbers only.

## Release notes

- Added this page.

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
