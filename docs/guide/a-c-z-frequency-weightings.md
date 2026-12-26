# Compute A, C and Z frequency weighting corrections

These functions are withdrawn: `a_weighting`, `c_weighting` and `frequency_weighting`.
The numbers of the curves were chosen by a committee, and no free source was found for their derivation.
Each call returns `Error::NoValue`. See [docs/WITHDRAWN.md](../WITHDRAWN.md).

## What a call returns

```rust
use ricemath_acoustics::{Error, Weighting, a_weighting, c_weighting, frequency_weighting};
let a = a_weighting(100.0_f64).unwrap_err();
let c = c_weighting(100.0_f64).unwrap_err();
let z = frequency_weighting(Weighting::Z, 100.0_f64).unwrap_err();
println!("{a}");
println!("{c}");
println!("{z}");
assert_eq!(a, c);
assert_eq!(a, z);
Ok::<(), Error>(())
```

Prints:

```text
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
```

## What you can do

Give the weighting values as inputs, or take the numbers from the standard that you own.

## Related

- [Source](../../src/weighting.rs) and [specification](../../spec/weighting.yaml).
- [Fractional-octave band frequencies](fractional-octave-band-frequencies.md): also withdrawn.
- [Combine decibel levels](combine-decibel-levels.md): `db_sum` of band levels.
