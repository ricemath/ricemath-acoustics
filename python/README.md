# pyrmathacoustics

Python package of [ricemath-acoustics](https://github.com/ricemath/ricemath-acoustics-rust): decibel
levels, IEC 61260-1 band frequencies, IEC 61672-1 weightings, reverberation times and room impulse
metrics. The wheel holds the C library of the crate and calls it through `ctypes`.

```sh
pip install pyrmathacoustics
```

```python
import pyrmathacoustics
```

Licence: MIT OR Apache-2.0.
