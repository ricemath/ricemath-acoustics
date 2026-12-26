# Find octave and third-octave band frequencies

These functions are withdrawn: `band_edges`, `band_index` and `exact_centre_frequency`.
No free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge.
Each call returns `Error::NoValue`. See [docs/WITHDRAWN.md](../WITHDRAWN.md).

## What a call returns

```rust
use ricemath_acoustics::{Error, band_edges, band_index, exact_centre_frequency};
let edges = band_edges::<f64>(3, 0).unwrap_err();
let index = band_index::<f64>(3, 500.0).unwrap_err();
let exact = exact_centre_frequency::<f64>(3, 0).unwrap_err();
println!("{edges}");
println!("{index}");
println!("{exact}");
assert_eq!(edges, index);
assert_eq!(edges, exact);
Ok::<(), Error>(())
```

Prints:

```text
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
no value: withdrawn: no clear free source, see docs/WITHDRAWN.md
```

## What you can do

Give the band edges as inputs, or take the numbers from the standard that you own.

## Related

- [Source](../../src/bands.rs) and [specification](../../spec/bands.yaml).
- [A, C and Z frequency weightings](a-c-z-frequency-weightings.md): also withdrawn.
- [Combine decibel levels](combine-decibel-levels.md): total of band levels.
