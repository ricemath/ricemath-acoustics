# Find octave and third-octave band frequencies

Compute the exact centre (mid-band) frequency and band edges, in Hz, of octave, third-octave or any 1/b-octave band.
The equations are those cited for IEC 61260-1: base-10 octave ratio `G = 10^(3/10)`, reference 1000 Hz.

## Get the third-octave band that holds a frequency

```rust
use ricemath_acoustics::{Error, band_edges, band_index, exact_centre_frequency};
let fraction = 3; // third octave; 1 is octave
let index = band_index(fraction, 500.0_f64)?;
let band = band_edges::<f64>(fraction, index)?;
let (lower, centre, upper) = (band.lower, band.centre, band.upper);
println!("band {index}: {lower:.2} / {centre:.2} / {upper:.2} Hz");
let exact = exact_centre_frequency::<f64>(fraction, index)?;
assert!((exact - centre).abs() < 1e-9);
assert!(lower <= 500.0 && 500.0 < upper);
assert!(band_edges::<f64>(0, index).is_err());
Ok::<(), Error>(())
```

Prints:

```text
band -3: 446.68 / 501.19 / 562.34 Hz
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `fraction` (b of 1/b octave) | none (`u32`) | At least 1 | `InvalidInput` |
| `index` (band number, 0 at the reference) | none (`i32`) | Any `i32` with a representable result | `NoValue` |
| `frequency` (`band_index`) | Hz | Finite, above 0 | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the bad argument.
`Error::NoValue { reason }` means a frequency is not finite or is below the smallest normal value of the type.
`band_index` also returns it when the index does not fit `i32`.

## Accuracy of the band functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. The worst errors are in `eps * scale` units, on the fixture rows only.
`band_index` rows within 1024 eps of a band edge are not in the fixtures.

| Function | Bound k f64 / f32 | Worst f64 | Worst f32 |
|---|---|---|---|
| `exact_centre_frequency` | 16 / 16 | 2.494 | 3.742 |
| `band_edges` | 64 / 256 | 14.563 | 33.236 |
| `band_index` | 16 / 16 | 0.000 | 0.000 |

## Pitfalls

- The results are exact frequencies, not the nominal (preferred) values printed on instruments.
- For an even `b`, the centre of band 0 is not 1000 Hz.
- Bands are base-10, not base-2.
- A band holds its lower edge. Use `band_index` for membership, not rounded upper edges.
- Near an edge, `f32` and `f64` can select different bands. `f32` also has a smaller range.
- These functions give frequencies. They do not filter a signal.
- IEC 61260-1 was not read for this crate. No conformance is claimed.

## Related

- [Source](../../src/bands.rs) and [specification](../../spec/bands.yaml).
- [A, C and Z frequency weightings](a-c-z-frequency-weightings.md): correction at a band centre.
- [Combine decibel levels](combine-decibel-levels.md): total of band levels.
