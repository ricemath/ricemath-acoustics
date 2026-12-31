# Worked examples
These examples show common sound calculations from room design, noise checks and frequency analysis.

## Combine two sound levels
Two independent machines produce 90 dB and 84 dB at the same reference. Find their combined level.

```rust
use ricemath_acoustics::db_sum;
let total = db_sum(&[90.0_f64, 84.0])?;
println!("{total:.2} dB");
Ok::<(), ricemath_acoustics::Error>(())
```

```python
from ricemath_acoustics import db_sum
total = db_sum([90.0, 84.0])
print(f"{total:.2f} dB")
```

```text
90.97 dB
```
The combined level helps estimate total exposure from both machines.

## Check a room echo
A room has volume 100 m³, 20 m² equivalent absorption and sound speed 343 m/s. Estimate its reverberation time.

```rust
use ricemath_acoustics::sabine_reverberation_time;
let time = sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.0)?;
println!("{time:.2} s");
Ok::<(), ricemath_acoustics::Error>(())
```

```python
from ricemath_acoustics import sabine_reverberation_time
time = sabine_reverberation_time(100.0, 20.0, 343.0, 0.0)
print(f"{time:.2f} s")
```

```text
0.81 s
```
The estimate helps decide whether a room needs more sound absorption.

## Find a band for a tone
A 500 Hz tone is measured. Find its third-octave band index.

```rust
use ricemath_acoustics::band_index;
let index = band_index::<f64>(3, 500.0)?;
println!("third-octave band {index}");
Ok::<(), ricemath_acoustics::Error>(())
```

```python
from ricemath_acoustics import band_index
index = band_index(3, 500.0)
print(f"third-octave band {index}")
```

```text
third-octave band -3
```
The band index shows where the tone belongs in a fractional-octave analysis.
