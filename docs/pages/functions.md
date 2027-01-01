# ricemath-acoustics

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-acoustics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

## In plain words

ricemath-acoustics is a small library for the math of [sound](https://en.wikipedia.org/wiki/Sound). You give it numbers about air, rooms, walls or recordings, and it gives you numbers such as a loudness in [decibels](https://en.wikipedia.org/wiki/Decibel) or an echo time in seconds.

**What you can do with it:**
- Find the speed of sound, the density of air and the wavelength of a tone from the temperature: [speed_of_sound_air](#speed_of_sound_air), [air_density](#air_density), [wavelength](#wavelength).
- Add, average and subtract sound levels in decibels in the right way: [db_sum](#db_sum), [db_mean](#db_mean), [db_difference](#db_difference), with [db_from_power_ratio](#db_from_power_ratio) and [power_ratio_from_db](#power_ratio_from_db) for the conversions.
- Turn a recorded sound pressure into one number for a noisy hour or a single event: [equivalent_level](#equivalent_level), [exposure_level](#exposure_level), [exceedance_level](#exceedance_level).
- Sort frequencies into [octave bands](https://en.wikipedia.org/wiki/Octave_band) and give a level the way a person hears it: [band_index](#band_index), [band_edges](#band_edges), [a_weighting](#a_weighting), [frequency_weighting](#frequency_weighting).
- Predict how long sound rings in a room from its size and its surfaces: [absorption_area](#absorption_area), [sabine_reverberation_time](#sabine_reverberation_time), [eyring_reverberation_time](#eyring_reverberation_time).
- Measure that echo time from a recorded <abbr title="the recording of a room's answer to one short, loud click">impulse response</abbr>: [schroeder_decay](#schroeder_decay), [decay_time](#decay_time).
- Judge how clear speech or music sounds in a room: [clarity](#clarity), [definition](#definition), [centre_time](#centre_time).
- Estimate how much sound a wall stops, and the pitch where a thin plate is weak: [mass_law_normal](#mass_law_normal), [mass_law_diffuse](#mass_law_diffuse), [critical_frequency](#critical_frequency).

**Who uses it:**
- Acoustic consultants predict the echo of a classroom or a hall before it is built.
- Occupational-health engineers turn a noisy shift of pressure measurements into one steady level.
- Building engineers compare walls and glass panels for sound insulation.
- Audio and software developers measure rooms, filter signals in bands and write sound meters.
- Students check their hand calculations in a course on [acoustics](https://en.wikipedia.org/wiki/Acoustics).

**Main topics:**
- [Decibels](https://en.wikipedia.org/wiki/Decibel): a scale that grows slowly, so that ten times more power adds 10 dB.
- [Speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound) in air: how fast a wave travels, from the temperature and the [ideal-gas law](https://en.wikipedia.org/wiki/Ideal_gas_law).
- [Octave bands](https://en.wikipedia.org/wiki/Octave_band): the standard way to split the pitch range into groups.
- [A-weighting](https://en.wikipedia.org/wiki/A-weighting): a correction that makes a meter hear like a person.
- [Sound exposure](https://en.wikipedia.org/wiki/Sound_exposure): the energy of sound over time, as Leq, SEL and Ln (see Words to know).
- [Reverberation](https://en.wikipedia.org/wiki/Reverberation): the echo that stays in a room after the source stops.
- [Impulse response](https://en.wikipedia.org/wiki/Impulse_response): the recording that tells you what a room does to sound.
- [Architectural acoustics](https://en.wikipedia.org/wiki/Architectural_acoustics): clarity, definition and other measures of how a room sounds.
- [Soundproofing](https://en.wikipedia.org/wiki/Soundproofing): how much sound a wall stops, from the mass law to the critical frequency.

**A small example.** Two machines of 60 dB each run together, and a room of 200 m³ has an absorption area of 14.5 m²:

```rust
use ricemath_acoustics::{db_sum, sabine_reverberation_time};
let level = db_sum(&[60.0_f64, 60.0])?;
println!("{level:.2} dB");
let t = sabine_reverberation_time(200.0_f64, 14.5, 343.0, 0.0)?;
println!("{t:.3} s");
```

```text
63.01 dB
2.222 s
```

Two equal sounds add 3 dB, not 60 dB. The room rings for about 2.2 seconds.

The library works with plain numbers. It does not read audio files or draw graphs. Each function checks its inputs. It gives an error when an input is wrong. It never gives a wrong number without a warning.

## Words to know

- **[Decibel](https://en.wikipedia.org/wiki/Decibel) (dB):** a unit for how strong a sound is, on a scale that grows slowly. Ten times more power adds 10 dB.
- **Level:** a sound strength in decibels, compared to a reference value.
- **Reference:** the fixed value that a level is compared to. For [sound pressure](https://en.wikipedia.org/wiki/Sound_pressure) in air it is 20 micropascals.
- **[Pressure](https://en.wikipedia.org/wiki/Sound_pressure):** the small push of the air that your ear senses. Its unit is the [pascal](https://en.wikipedia.org/wiki/Pascal_(unit)) (Pa).
- **[Absolute pressure](https://en.wikipedia.org/wiki/Absolute_pressure):** the pressure measured from a perfect vacuum, not from the air around you. Use it for `air_density`.
- **[Kelvin](https://en.wikipedia.org/wiki/Kelvin) (K):** the temperature scale that starts at absolute zero. Add 273.15 to a Celsius value.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a simple model of a gas, where pressure, volume and temperature follow one rule. Dry air follows it well.
- **[Frequency](https://en.wikipedia.org/wiki/Frequency):** how many times each second a sound wave repeats. Its unit is the [hertz](https://en.wikipedia.org/wiki/Hertz) (Hz). A high frequency sounds high.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance in metres between two equal points of a sound wave.
- **[Octave band](https://en.wikipedia.org/wiki/Octave_band):** a group of frequencies from one frequency to about double that frequency. A third-octave band is narrower: three of them fill one octave.
- **Band edge:** the lowest or the highest frequency of a band.
- **Centre frequency:** the frequency in the middle of a band.
- **[Frequency weighting](https://en.wikipedia.org/wiki/Weighting_filter) (A, C, Z):** a correction in dB that makes a meter hear like a person. [A](https://en.wikipedia.org/wiki/A-weighting) follows quiet hearing. C follows loud hearing. Z adds nothing.
- **<abbr title="equivalent continuous level: the steady level that has the same sound energy as the changing sound">Leq</abbr> (equivalent level):** the steady level that has the same sound energy as a changing sound.
- **<abbr title="sound exposure level: the total energy of an event, written as the level of a one-second sound">SEL</abbr> (sound exposure level):** the total sound energy of an event, shown as the level of a one-second sound. See [sound exposure](https://en.wikipedia.org/wiki/Sound_exposure).
- **<abbr title="exceedance level: the level that the sound is louder than for n percent of the time">Ln</abbr> (exceedance level):** the level that the sound is louder than for n percent of the time. It is a [percentile](https://en.wikipedia.org/wiki/Percentile) of the levels.
- **[Impulse response](https://en.wikipedia.org/wiki/Impulse_response):** the list of numbers that a room gives back after a short loud click.
- **[Sample rate](https://en.wikipedia.org/wiki/Sampling_(signal_processing)):** how many numbers each second an audio signal has. Its unit is Hz.
- **[Reverberation](https://en.wikipedia.org/wiki/Reverberation) time:** the time that a sound needs to fall by 60 dB in a room. It is the length of the echo.
- **Decay curve:** a line that shows how fast the sound energy in a room falls.
- **<abbr title="early decay time: the reverberation time from the first 10 dB of the decay curve">EDT</abbr>, <abbr title="the reverberation time from the part of the decay curve between -5 dB and -25 dB">T20</abbr>, <abbr title="the reverberation time from the part of the decay curve between -5 dB and -35 dB">T30</abbr>:** three ways to measure reverberation time, from different parts of the decay curve.
- **[Least-squares line](https://en.wikipedia.org/wiki/Linear_regression):** the straight line that fits a set of points best. `decay_time` fits one to the decay curve.
- **[Absorption coefficient](https://en.wikipedia.org/wiki/Absorption_(acoustics)):** a number from 0 to 1 for a surface. 0 means it reflects all sound. 1 means it takes in all sound.
- **Absorption area:** the surface area times its absorption coefficient, added for all surfaces.
- **Air attenuation:** how much the air itself takes in, in 1/m. Give 0 to ignore it.
- **Sabine, Eyring, Millington:** three methods to find the reverberation time of a room from its absorption. See [Reverberation](https://en.wikipedia.org/wiki/Reverberation) for the first two.
- **[Clarity](https://en.wikipedia.org/wiki/Architectural_acoustics) (C50, C80):** how much early sound there is compared to late sound. It shows how clear speech or music is.
- **Definition (D50):** the part of the sound energy that comes early, as a fraction from 0 to 1.
- **Centre time:** the average arrival time of the sound energy.
- **<abbr title="transmission loss: how many dB a wall removes from the sound that goes through it">Transmission loss</abbr>:** how many dB a wall removes from the sound that goes through it. A related measure is the [sound reduction index](https://en.wikipedia.org/wiki/Sound_reduction_index).
- **Mass law:** the rule that a heavier wall stops more sound. See [soundproofing](https://en.wikipedia.org/wiki/Soundproofing).
- **<abbr title="a wall with no stiffness: it moves like a heavy curtain">Limp wall</abbr>:** the wall model of the mass law. Its only property is its mass.
- **[Surface mass](https://en.wikipedia.org/wiki/Area_density):** the mass of a wall for each square metre, in kg/m^2.
- **<abbr title="sound that hits the wall straight on, at right angles to its face">Normal incidence</abbr>:** sound that hits the wall straight on. A <abbr title="sound that comes from all directions with the same strength, as in a room">diffuse field</abbr> comes from all directions.
- **Critical frequency:** the frequency where a thin plate lets more sound through than the mass law says.
- **[Young's modulus](https://en.wikipedia.org/wiki/Young%27s_modulus):** how stiff a material is, in pascal.
- **[Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio):** how much a material gets thinner when you stretch it. It has no unit.
- **[Impedance](https://en.wikipedia.org/wiki/Acoustic_impedance):** how much the air resists the movement of sound. Its unit is the [rayl](https://en.wikipedia.org/wiki/Rayl).
- **<abbr title="a pole frequency is a fixed frequency in the weighting equation, where the curve bends">Pole frequency</abbr>:** one of the fixed frequencies in the A and C weighting equations.

## How the parts fit together

![Map of the function groups: air feeds wavelength, room times and wall insulation; a measured impulse response feeds the decay curve, the reverberation time and the clarity values; decibel, band and weighting functions combine levels.](../images/acoustics-map.svg)

- **Air** ([speed_of_sound_air](#speed_of_sound_air), [air_density](#air_density), [characteristic_impedance_air](#characteristic_impedance_air), [wavelength](#wavelength)) comes first. Its speed feeds [wavelength](#wavelength), the room times and [critical_frequency](#critical_frequency). Its impedance feeds the two mass-law functions.
- **Frequency bands** ([exact_centre_frequency](#exact_centre_frequency), [band_edges](#band_edges), [band_index](#band_index)) give the bands in which you report levels. Use [band_index](#band_index) to find the band of a frequency, then [band_edges](#band_edges) for its limits.
- **Decibel arithmetic** ([db_sum](#db_sum), [db_mean](#db_mean), [db_difference](#db_difference), and the four ratio conversions) combines levels. Use it after you have levels for each band, each source or each hour.
- **Sound levels over time** ([equivalent_level](#equivalent_level), [exposure_level](#exposure_level), [exposure_level_from_leq](#exposure_level_from_leq), [exceedance_level](#exceedance_level)) starts from pressure samples or from a list of levels. Use [exposure_level_from_leq](#exposure_level_from_leq) when you know the average level and the time, but not the samples.
- **Frequency weighting** ([a_weighting](#a_weighting), [c_weighting](#c_weighting), [frequency_weighting](#frequency_weighting)) gives a correction for each frequency. Add it to the level of a band, then combine the bands with [db_sum](#db_sum).
- **Room absorption and reverberation time** works from the room: first [absorption_area](#absorption_area) or [mean_absorption_coefficient](#mean_absorption_coefficient), then one of [sabine_reverberation_time](#sabine_reverberation_time), [eyring_reverberation_time](#eyring_reverberation_time) or [millington_reverberation_time](#millington_reverberation_time). Use Sabine for a room with little absorption, Eyring for much absorption, and Millington when the surfaces differ a lot.
- **Reverberation from a measured decay** works from a recording: [schroeder_decay](#schroeder_decay) makes the decay curve, and [decay_time](#decay_time) or [decay_time_between](#decay_time_between) reads the time from it. Compare the result with the predicted time of the room group.
- **Clarity and definition** ([clarity](#clarity), [definition](#definition), [centre_time](#centre_time)) also work from the impulse response. They do not need the decay curve.
- **Wall sound insulation** ([mass_law_normal](#mass_law_normal), [mass_law_diffuse](#mass_law_diffuse), [critical_frequency](#critical_frequency)) is separate from the room group. Use the mass law for the loss of a limp wall, and the critical frequency to find where a real plate does worse.

The usual order of calls for a room is: air, then absorption, then reverberation time. The usual order for a recording is: impulse response, then decay curve, then reverberation time or clarity.

A function named `name` takes `f64`; `name_f32` takes `f32` and rounds its result one time; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. An exact rational formula gives an exact ratio result. Otherwise, each input ratio rounds once before the plain calculation. A 64-bit integer that `f64` cannot hold gives an error. The full list is in `docs/number-forms.tsv`. For example, `speed_of_sound_air(293.15_f64)` returns `343.236` m/s, and `speed_of_sound_air_f32(293.15_f32)` returns `343.236` m/s.

## Air

### speed_of_sound_air

**Sources:** method in `docs/methods/air.md#speed_of_sound_air` (complete).

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**More detail:** The result is how fast a sound wave travels through dry air at that temperature. The speed grows with the square root of the temperature: `c = sqrt(gamma R T / M)`, with `gamma = 1.4`, `R = 8.314462618 J/(mol K)` and `M = 0.0289645 kg/mol`. The method is the [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas_law) model of the [speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound). At 293.15 K (20 degrees Celsius) the result is about 343.2 m/s. The model has no humidity term.

**How it fits:** Pass the result as `speed` to [wavelength](#wavelength), to the room times such as [sabine_reverberation_time](#sabine_reverberation_time), and to [critical_frequency](#critical_frequency). Use the same temperature for [air_density](#air_density).

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

The `Measured` type is the shared type of the ricemath libraries (`ricemath_core::measured`, alias `num_core`); this library exports it again at `ricemath_acoustics::uncertain`. `Measured::from_fraction` gives an input with no uncertainty.

**Uncertain form:** `speed_of_sound_air_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: temperature > 0 K. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### air_density

**Sources:** method in `docs/methods/air.md#air_density` (complete).

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**More detail:** The result is the mass of one cubic metre of dry air. It follows the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law): `rho = p M / (R T)`, with the same `R` and `M` as in [speed_of_sound_air](#speed_of_sound_air). At 293.15 K and 101325 Pa the result is about 1.204 kg/m^3. Hot air is lighter than cold air at the same pressure. The model has no humidity term.

**How it fits:** [characteristic_impedance_air](#characteristic_impedance_air) multiplies this density by the speed of sound in one call. Use the same temperature as for [speed_of_sound_air](#speed_of_sound_air).

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the ideal-gas rule for dry air.

**Uncertain form:** `air_density_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: temperature > 0 K; pressure > 0 Pa. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### characteristic_impedance_air

**Sources:** method in `docs/methods/air.md#characteristic_impedance_air` (complete).

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**More detail:** The [characteristic impedance](https://en.wikipedia.org/wiki/Acoustic_impedance) of a medium is the ratio of the sound pressure to the speed of the air particles in a plane wave. A larger value means that the air pushes back harder. The function computes `Z = rho c = p sqrt(gamma M / (R T))` for dry air. At 293.15 K and 101325 Pa the result is about 413.3 rayl. The unit [rayl](https://en.wikipedia.org/wiki/Rayl) is pascal second per metre.

**How it fits:** Pass the result as `impedance` to [mass_law_normal](#mass_law_normal) and [mass_law_diffuse](#mass_law_diffuse). It combines [air_density](#air_density) and [speed_of_sound_air](#speed_of_sound_air).

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It multiplies the air density by the speed of sound.

**Uncertain form:** `characteristic_impedance_air_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: temperature > 0 K; pressure > 0 Pa. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### wavelength

**Sources:** method in `docs/methods/air.md#wavelength` (complete).

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**More detail:** The [wavelength](https://en.wikipedia.org/wiki/Wavelength) is the length of one full wave in space: `lambda = c / f`. A low frequency has a long wavelength, and a high frequency has a short one. The units can be any consistent set, for example m/s and Hz give metres. With 343 m/s and 1000 Hz the result is 0.343 m.

**How it fits:** Get `speed` from [speed_of_sound_air](#speed_of_sound_air). Compare the wavelength with the size of a room or an absorber to see which sound it affects.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It divides the speed by the frequency.

**Uncertain form:** `wavelength_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: speed > 0; frequency > 0. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

## Frequency bands

Bands cut the pitch range into groups of equal width on a logarithmic scale. The drawing shows the octave band and the third-octave band around 1000 Hz, with the edges that [band_edges](#band_edges) returns.

![Two bars on a logarithmic frequency axis: the octave band from 707.9 to 1412.5 Hz and the third-octave band from 891.3 to 1122.0 Hz, both centred on 1000 Hz.](../images/acoustics-octave-bands.svg)

### exact_centre_frequency

**Sources:** IEC 2014, eq. 2 and Table 1 of martin2021 (via); method in `docs/methods/bands.md#exact_centre_frequency` (complete).

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**More detail:** Octave bands split the range of [frequencies](https://en.wikipedia.org/wiki/Frequency) into groups of equal width on a logarithmic scale. This library uses the base-10 [octave](https://en.wikipedia.org/wiki/Octave) ratio `G = 10^(3/10)`, which is about 1.995 and not exactly 2. The centre of band `x` is `1000 G^(x/b)` for an odd `fraction` `b`, and `1000 G^((2x + 1)/(2b))` for an even `b`. For `fraction` 3 and `index` 1 the result is 1258.9 Hz. The result is the exact value, not a rounded label.

**How it fits:** [band_edges](#band_edges) gives this centre together with the two limits. Use [band_index](#band_index) to find the `index` of a frequency that you measured.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

**Method:** It uses the base-10 octave ratio from 1000 Hz.

**Uncertain form:** `exact_centre_frequency` takes plain numbers only. It has no uncertain form and no warning.

### band_edges

**Sources:** IEC 2014, eq. 2 and Table 1 of martin2021 (via); method in `docs/methods/bands.md#band_edges` (complete).

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**More detail:** A band is the group of frequencies between its `lower` and its `upper` edge. The edges are the exact centre frequency times `G^(-1/(2b))` and `G^(1/(2b))`, with `G = 10^(3/10)` as in [exact_centre_frequency](#exact_centre_frequency). For an [octave band](https://en.wikipedia.org/wiki/Octave_band) (`fraction` 1) at `index` 0 the edges are 707.9 Hz and 1412.5 Hz. For a third-octave band (`fraction` 3) at `index` 0 they are 891.3 Hz and 1122.0 Hz. The centre is 1000 Hz in both cases.

**How it fits:** Find the `index` with [band_index](#band_index) first. Use [exact_centre_frequency](#exact_centre_frequency) when you need only the middle.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

**Method:** It puts the edges half a band below and above the exact centre frequency.

**Uncertain form:** `band_edges` takes plain numbers only. It has no uncertain form and no warning.

### band_index

**Sources:** IEC 2014, eq. 2 and Table 1 of martin2021 (via); method in `docs/methods/bands.md#band_index` (complete).

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**More detail:** The function answers the question: in which [octave band](https://en.wikipedia.org/wiki/Octave_band) does this frequency fall? It first computes `t = (10 b / 3) log10(f / 1000)` and rounds it to a guess. Then it checks the guess against the band edges of its neighbours and moves by one band when needed. A band holds its own lower edge, but not its upper edge. For `fraction` 3, the frequencies 1000 Hz and 1100 Hz are both in band 0.

**How it fits:** Use the band number with [band_edges](#band_edges) or [exact_centre_frequency](#exact_centre_frequency) to see the limits or the label of the band. It is the inverse of those two functions.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

**Method:** It makes a first guess with a logarithm. Then it checks the guess against the band edges.

**Uncertain form:** `band_index` takes plain numbers only. It has no uncertain form and no warning.

## Decibel arithmetic

### db_from_power_ratio

**Sources:** method in `docs/methods/db.md#db_from_power_ratio` (complete).

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**More detail:** The [decibel](https://en.wikipedia.org/wiki/Decibel) compares two powers on a [logarithmic](https://en.wikipedia.org/wiki/Logarithm) scale: `L = 10 log10(ratio)`. A ratio of 2 gives 3.01 dB, and a ratio of 10 gives 10 dB. A ratio below 1 gives a negative level. A ratio of 0 has no finite level, so the function returns an error.

**How it fits:** Use [db_from_amplitude_ratio](#db_from_amplitude_ratio) for pressures and voltages. [power_ratio_from_db](#power_ratio_from_db) is the inverse.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 10 times the base-10 logarithm of the ratio.

**Uncertain form:** `db_from_power_ratio_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: ratio >= 0; zero produces NoValue. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### db_from_amplitude_ratio

**Sources:** method in `docs/methods/db.md#db_from_amplitude_ratio` (complete).

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**More detail:** Power grows with the square of an amplitude such as a sound pressure or a voltage (a [root-power quantity](https://en.wikipedia.org/wiki/Root-power_quantity)). So the level is `L = 20 log10(ratio)`, with a factor 20 and not 10. A ratio of 2 gives 6.02 dB. A ratio of 0 has no finite level, so the function returns an error.

**How it fits:** To go from raw pressure samples to a level in one call, use [equivalent_level](#equivalent_level). [amplitude_ratio_from_db](#amplitude_ratio_from_db) is the inverse, and [db_from_power_ratio](#db_from_power_ratio) is the power version.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Method:** It computes 20 times the base-10 logarithm of the ratio.

**Uncertain form:** `db_from_amplitude_ratio_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: ratio >= 0; zero produces NoValue. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### power_ratio_from_db

**Sources:** method in `docs/methods/db.md#power_ratio_from_db` (complete).

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**More detail:** This is the inverse of [db_from_power_ratio](#db_from_power_ratio): `ratio = 10^(level / 10)`. A level of 3 dB gives a ratio of about 1.995, and 0 dB gives exactly 1. A negative level gives a ratio below 1. A level so large that the ratio does not fit in the float type gives an error.

**How it fits:** Use [amplitude_ratio_from_db](#amplitude_ratio_from_db) when the level belongs to a pressure or a voltage.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 10.

**Uncertain form:** `power_ratio_from_db_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: finite level; finite output (underflow to zero is accepted). The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### amplitude_ratio_from_db

**Sources:** method in `docs/methods/db.md#amplitude_ratio_from_db` (complete).

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**More detail:** This is the inverse of [db_from_amplitude_ratio](#db_from_amplitude_ratio): `ratio = 10^(level / 20)`. A level of 6 dB gives a ratio of about 1.995. Use it to get a sound pressure from a level and a reference: multiply the ratio by the reference pressure.

**How it fits:** Use [power_ratio_from_db](#power_ratio_from_db) when the level belongs to a power.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Method:** It computes 10 to the power of the level divided by 20.

**Uncertain form:** `amplitude_ratio_from_db_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: finite level; finite output (underflow to zero is accepted). The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### db_sum

**Sources:** method in `docs/methods/db.md#db_sum` (complete).

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**More detail:** Levels in [decibels](https://en.wikipedia.org/wiki/Decibel) do not add like plain numbers. The sound energies add, so the function computes `10 log10(sum of 10^(L_i / 10))`. Two sounds of 60 dB give 63.01 dB. The function subtracts the largest level before it sums, so that a very high level does not overflow the float type.

**How it fits:** Use [db_mean](#db_mean) for an average instead of a total. [db_difference](#db_difference) undoes one step of this sum. To add the bands of a weighted spectrum, add the correction of [a_weighting](#a_weighting) to each band first.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds the energies of the levels and turns the sum back into dB.

**Uncertain form:** `db_sum` takes plain numbers only. It has no uncertain form and no warning.

### db_mean

**Sources:** method in `docs/methods/db.md#db_mean` (complete).

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**More detail:** The mean of levels is a mean of energies: `10 log10((1/n) sum of 10^(L_i / 10))`. The mean of 60 dB and 70 dB is 67.40 dB, not 65 dB. The weights are equal, so the sounds must last equally long. For samples of pressure, [equivalent_level](#equivalent_level) does the same in one call.

**How it fits:** [db_sum](#db_sum) gives the total instead of the mean. The two differ by `10 log10(n)` for `n` levels.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It takes the mean of the energies of the levels and turns it back into dB.

**Uncertain form:** `db_mean` takes plain numbers only. It has no uncertain form and no warning.

### db_difference

**Sources:** method in `docs/methods/db.md#db_difference` (complete).

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**More detail:** Use it to remove background noise from a measurement. It subtracts the energy of the background from the energy of the total: `10 log10(10^(total / 10) - 10^(background / 10))`. A total of 70 dB with a background of 60 dB gives 69.54 dB for the source. The total must be greater than the background, or the energy is 0 or negative and the function returns an error.

**How it fits:** It is the opposite of [db_sum](#db_sum). Both levels need the same reference and the same weighting.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

**Method:** It subtracts the energy of the background from the energy of the total.

**Uncertain form:** `db_difference_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: finite total > finite background; computed difference > 0. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

## Reverberation from a measured decay

The decay curve falls with time. [decay_time](#decay_time) fits a line to one part of it and scales the slope to a fall of 60 dB. The drawing shows the three standard parts (illustration, not to scale).

![A falling decay curve from 0 dB to -60 dB with three bars that mark the fit ranges of EDT (0 to -10 dB), T20 (-5 to -25 dB) and T30 (-5 to -35 dB).](../images/acoustics-decay-ranges.svg)

### schroeder_decay

**Sources:** Hak and others 2012, Table I, p. 909 (direct); Goswami 2026, eq. 2 to 4 (direct); Schroeder 1965, missing (none); method in `docs/methods/decay.md#schroeder_decay` (complete).

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**More detail:** The decay curve shows how much sound energy is still left at each moment, in dB below the start. At sample `i` it is `10 log10` of the energy from `i` to the end, divided by the total energy. The function adds the squared samples backwards from the end, which is the Schroeder integration. The curve starts at exactly 0 dB and does not rise. The four samples 1, 0.5, 0.25 and 0.125 give 0, -6.07, -12.30 and -19.29 dB. A tail of zeros gives minus infinity.

**How it fits:** [decay_time](#decay_time) and [decay_time_between](#decay_time_between) build this curve themselves in `scratch`, so you do not need to call this function first. Call it when you want to look at the curve.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared samples from the end to the start and divides by the total (backward integration).

**Uncertain form:** `schroeder_decay` takes plain numbers only. It has no uncertain form and no warning.

### decay_time

**Sources:** withdrawn; see the page of closed functions.

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**More detail:** The [reverberation time](https://en.wikipedia.org/wiki/Reverberation) is the time that the sound needs to fall by 60 dB. A recording rarely has 60 dB of clean decay, so the function fits a [least-squares line](https://en.wikipedia.org/wiki/Linear_regression) to a part of the decay curve and scales its slope to 60 dB: `T = -60 / slope`. `EarlyDecay` uses 0 to -10 dB, `T20` uses -5 to -25 dB and `T30` uses -5 to -35 dB. The result is always a 60 dB time, so a T20 is not the time for a fall of 20 dB. It fails when the curve never reaches the end of the range.

**How it fits:** It uses the curve of [schroeder_decay](#schroeder_decay). Use [decay_time_between](#decay_time_between) for a range of your own. Compare the result with the prediction of [sabine_reverberation_time](#sabine_reverberation_time).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve over the range and scales its slope to 60 dB.

**Uncertain form:** `decay_time` takes plain numbers only. It has no uncertain form and no warning.

### decay_time_between

**Sources:** Goswami 2026, eq. 7 and T = -60/slope (direct); Schroeder 1965, missing (none); method in `docs/methods/decay.md#decay_time_between` (complete).

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**More detail:** This is [decay_time](#decay_time) with a range that you choose. The function takes the points of the decay curve between `start_db` and `end_db`, fits a [least-squares line](https://en.wikipedia.org/wiki/Linear_regression) and returns `-60 / slope` in seconds. `start_db` must be 0 or less, and `end_db` must be lower than `start_db`. At least two samples must fall in the range.

**How it fits:** Use [decay_time](#decay_time) for the standard EDT, T20 and T30. The decay curve comes from [schroeder_decay](#schroeder_decay).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `start_db`: the level where the fit starts, in dB. Finite and 0 or less.
- `end_db`: the level where the fit ends, in dB. Finite and lower than `start_db`.
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).

**Method:** It fits a straight line to the decay curve between the two levels and scales its slope to 60 dB.

**Uncertain form:** `decay_time_between` takes plain numbers only. It has no uncertain form and no warning.

## Sound levels over time

### equivalent_level

**Sources:** method in `docs/methods/levels.md#equivalent_level` (complete).

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**More detail:** A noise that changes has no single level, so Leq is the steady level that has the same energy over the same time. The function computes `10 log10(mean(p^2) / reference^2)`. It scales the samples by their largest value before it squares them, so that big pressures do not overflow. Use the usual reference of 20 micropascals for air. The sound pressure level and its reference are explained in [sound pressure](https://en.wikipedia.org/wiki/Sound_pressure).

**How it fits:** [exposure_level](#exposure_level) uses the same energy but does not divide by the time. To average levels that you already have, use [db_mean](#db_mean).

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It takes the mean of the squared pressures and compares it to the squared reference.

**Uncertain form:** `equivalent_level` takes plain numbers only. It has no uncertain form and no warning.

### exposure_level

**Sources:** method in `docs/methods/levels.md#exposure_level` (complete).

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**More detail:** The [sound exposure level](https://en.wikipedia.org/wiki/Sound_exposure) (SEL) puts the energy of a whole event into one number, as if it all happened in one second. The function computes `10 log10((sum of p^2 / sample_rate) / reference^2)`. A longer event of the same loudness gives a higher SEL. For a whole recording of `n` samples, SEL equals [equivalent_level](#equivalent_level) plus `10 log10(n / sample_rate)`.

**How it fits:** If you know only the average level and the time, use [exposure_level_from_leq](#exposure_level_from_leq). [equivalent_level](#equivalent_level) gives the average instead of the total.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It adds the squared pressures, divides by the sample rate and compares the result to the squared reference.

**Uncertain form:** `exposure_level` takes plain numbers only. It has no uncertain form and no warning.

### exposure_level_from_leq

**Sources:** method in `docs/methods/levels.md#exposure_level_from_leq` (complete).

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**More detail:** This shortcut uses the link between the two levels: `SEL = Leq + 10 log10(duration)`, with the duration in seconds. A level of 80 dB for 10 seconds gives 90 dB. A duration of 1 second gives the same number as the level.

**How it fits:** Get the `leq` from [equivalent_level](#equivalent_level). [exposure_level](#exposure_level) does the whole job from the pressure samples.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It adds 10 times the base-10 logarithm of the duration in seconds to the level.

**Uncertain form:** `exposure_level_from_leq_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: finite leq; duration > 0. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### exceedance_level

**Sources:** method in `docs/methods/levels.md#exceedance_level` (complete).

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**More detail:** Ln is a [percentile](https://en.wikipedia.org/wiki/Percentile) of the levels. L10 is the level that was passed for 10 percent of the time, and it shows the loud peaks. L90 shows the quiet background. The function sorts the levels, largest first, and picks the level at rank `r`, the smallest whole number of 1 or more with `100 r >= percent * count`. For the five levels 50, 60, 70, 80 and 90 dB, L10 is 90 dB and L50 is 70 dB.

**How it fits:** Feed it levels that you measured in short steps, for example one level for each second. [equivalent_level](#equivalent_level) gives the energy average of the same data. It changes the order of your list, so copy the list first if you need it.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

**Method:** It sorts the levels and picks the one at the nearest rank.

**Uncertain form:** `exceedance_level` takes plain numbers only. It has no uncertain form and no warning.

## Wall sound insulation

### mass_law_normal

**Sources:** method in `docs/methods/partition.md#mass_law_normal` (complete).

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**More detail:** The [mass law](https://en.wikipedia.org/wiki/Soundproofing) says that a limp wall stops more sound when it is heavier or when the frequency is higher. With `a = pi f m / Z`, the loss is `TL = 10 log10(1 + a^2)` dB. A wall of 10 kg/m^2 at 1000 Hz in air of 413 rayl gives 37.6 dB. When `a` is well above 1, doubling the mass or the frequency adds about 6 dB. The code uses a form that stays exact for a small `a`. See also [transmission loss](https://en.wikipedia.org/wiki/Sound_reduction_index).

**How it fits:** Take `impedance` from [characteristic_impedance_air](#characteristic_impedance_air). [mass_law_diffuse](#mass_law_diffuse) is the version for a room. Near [critical_frequency](#critical_frequency) a real plate does worse than this law says.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall at normal incidence.

**Uncertain form:** `mass_law_normal_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: surface_mass, frequency, impedance > 0; finite a = pi frequency surface_mass / impedance. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: N: a = 1 (stable-form switch). Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

### mass_law_diffuse

**Sources:** method in `docs/methods/partition.md#mass_law_diffuse` (complete).

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**More detail:** In a room, sound hits the wall from many angles. The function averages the transmission of the limp wall over all angles from 0 up to `limit_angle`, with the weight `sin(theta) cos(theta)`. It gives a closed form with a logarithm, not a numerical sum. The wall of 10 kg/m^2 at 1000 Hz with a limit angle of 78 degrees (1.361 rad) gives 32.5 dB, lower than the 37.6 dB at normal incidence. The angle is in radians and at most pi/2.

**How it fits:** Use it instead of [mass_law_normal](#mass_law_normal) when sound comes from all directions. Take `impedance` from [characteristic_impedance_air](#characteristic_impedance_air).

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limit_angle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Method:** It uses the mass law for a limp wall and averages it over all angles up to the limit angle.

**Uncertain form:** `mass_law_diffuse_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: surface_mass, frequency, impedance > 0; 0 < limit_angle <= T::PI/2; finite a and q. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: D: q = MIN_POSITIVE (zero clamp). Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

### critical_frequency

**Sources:** method in `docs/methods/partition.md#critical_frequency` (complete).

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**More detail:** A thin plate bends in waves. At the critical frequency, the bending wave in the plate and the sound wave in the air have the same wavelength along the surface, and the plate lets much more sound through. The formula is `fc = (c^2 / (2 pi h)) sqrt(12 rho (1 - nu^2) / E)`, from [plate theory](https://en.wikipedia.org/wiki/Plate_theory) with [Young's modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) `E` and [Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) `nu`. A board of 12 mm with `E` = 3.0e9 Pa, density 800 kg/m^3 and Poisson ratio 0.3 gives 2662.7 Hz in air at 343 m/s. A thicker plate has a lower critical frequency.

**How it fits:** Take `speed` from [speed_of_sound_air](#speed_of_sound_air). The mass-law functions [mass_law_normal](#mass_law_normal) and [mass_law_diffuse](#mass_law_diffuse) do not show this dip.

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `young_modulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poisson_ratio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the plate bending formula for the frequency where the plate wave and the air wave match.

**Uncertain form:** `critical_frequency_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: speed, thickness, young_modulus, density > 0; poisson_ratio in [0,1). The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

## Room absorption and reverberation time

### absorption_area

**Sources:** method in `docs/methods/room.md#absorption_area` (complete).

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**More detail:** Each surface takes in a part of the sound that hits it. The [absorption coefficient](https://en.wikipedia.org/wiki/Absorption_(acoustics)) says how large that part is. The absorption area is the sum of `S_i * alpha_i` over all surfaces. Two walls of 80 m^2 and 120 m^2 with a coefficient of 0.2 give 40 m^2. The unit is the unit of the areas.

**How it fits:** Pass the result to [sabine_reverberation_time](#sabine_reverberation_time). [mean_absorption_coefficient](#mean_absorption_coefficient) divides it by the total area.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

**Method:** It multiplies each area by its coefficient and adds the results.

**Uncertain form:** `absorption_area` takes plain numbers only. It has no uncertain form and no warning.

### mean_absorption_coefficient

**Sources:** method in `docs/methods/room.md#mean_absorption_coefficient` (complete).

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**More detail:** The result is the absorption coefficient that one surface of the same total area would need to take in the same amount of sound: `sum(S_i alpha_i) / sum(S_i)`. Large surfaces count more than small ones. The two walls of the example under [absorption_area](#absorption_area) give 0.2. The total area must be greater than 0.

**How it fits:** Pass the result and the total area to [eyring_reverberation_time](#eyring_reverberation_time). It builds on [absorption_area](#absorption_area).

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

**Method:** It divides the absorption area by the total area.

**Uncertain form:** `mean_absorption_coefficient` takes plain numbers only. It has no uncertain form and no warning.

### sabine_reverberation_time

**Sources:** method in `docs/methods/room.md#sabine_reverberation_time` (complete).

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**More detail:** The [Sabine](https://en.wikipedia.org/wiki/Wallace_Clement_Sabine) formula links the echo time to the room volume `V` and the absorption area `A`: `T = 24 ln(10) V / (c (A + 4 m V))`, where `c` is the speed of sound and `m` is the air attenuation. At 343 m/s the constant `24 ln(10) / c` is about 0.161 s/m. A room of 200 m^3 with an absorption area of 14.5 m^2 gives 2.222 s. The formula is best for a room with little absorption. See [reverberation](https://en.wikipedia.org/wiki/Reverberation).

**How it fits:** Get `absorption_area` from [absorption_area](#absorption_area) and `speed` from [speed_of_sound_air](#speed_of_sound_air). Use [eyring_reverberation_time](#eyring_reverberation_time) for a room with much absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorption_area`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Sabine formula.

**Uncertain form:** `sabine_reverberation_time_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: volume, speed > 0; absorption_area, attenuation >= 0; denominator > 0. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: none, so every output is available.

### eyring_reverberation_time

**Sources:** method in `docs/methods/room.md#eyring_reverberation_time` (complete).

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**More detail:** The Eyring formula replaces the absorption area of Sabine by `-S ln(1 - alpha)`, with the total surface `S` and the mean coefficient `alpha`: `T = 24 ln(10) V / (c (-S ln(1 - alpha) + 4 m V))`. For a small `alpha` the two formulas agree. For `alpha` = 1 the time is 0, as in a room with no echo. A room of 200 m^3 and 100 m^2 of surface with a mean coefficient of 0.145 gives 2.057 s. See [reverberation](https://en.wikipedia.org/wiki/Reverberation).

**How it fits:** Get the mean coefficient from [mean_absorption_coefficient](#mean_absorption_coefficient). [sabine_reverberation_time](#sabine_reverberation_time) is the simpler formula, and [millington_reverberation_time](#millington_reverberation_time) counts each surface on its own.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surface_area`: total area of all room surfaces in m^2. Finite and greater than 0.
- `mean_coefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Method:** It uses the Eyring formula.

**Uncertain form:** `eyring_reverberation_time_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: volume, surface_area, speed > 0; mean_coefficient in [0,1]; attenuation >= 0; denominator > 0. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: B: mean_coefficient = 1 endpoint, value 0, left slope -infinity. Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

### millington_reverberation_time

**Sources:** method in `docs/methods/room.md#millington_reverberation_time` (complete).

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**More detail:** The Millington formula sums the logarithm term for each surface: `T = 24 ln(10) V / (c (sum of -S_i ln(1 - alpha_i) + 4 m V))`. This helps when one wall is very absorbent and the others are not. When all coefficients are equal, it gives the same time as [eyring_reverberation_time](#eyring_reverberation_time). Two surfaces of 80 m^2 and 120 m^2 with a coefficient of 0.2, in a room of 100 m^3 at 343 m/s, give 0.361 s.

**How it fits:** It takes the same `areas` and `coefficients` as [absorption_area](#absorption_area), so you do not need to total them first. Compare it with [sabine_reverberation_time](#sabine_reverberation_time).

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

**Method:** It uses the Millington formula, which adds one logarithm term for each surface.

**Uncertain form:** `millington_reverberation_time` takes plain numbers only. It has no uncertain form and no warning.

## Clarity and definition

### clarity

**Sources:** Hak and others 2012, Table I, p. 909 (direct); Goswami 2026, eq. 9 to 11 (direct); method in `docs/methods/clarity.md#clarity` (complete).

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**More detail:** Clarity compares the energy that arrives early with the energy that arrives late: `C = 10 log10(Ee / El)`. A sample is early when `i + 1/2 < early_time * sample_rate`. Use 0.05 s for C50 (speech) and 0.08 s for C80 (music). The toy response 1, 0.5, 0.25, 0.125 at 4 Hz with an early time of 0.5 s has `Ee` = 1.25 and `El` = 0.078125, so the clarity is 12.04 dB. See [architectural acoustics](https://en.wikipedia.org/wiki/Architectural_acoustics).

**How it fits:** [definition](#definition) gives the early part as a fraction instead of dB. [centre_time](#centre_time) needs no early time. All three start from the same impulse response as [schroeder_decay](#schroeder_decay).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

**Method:** It computes 10 times the base-10 logarithm of the early energy divided by the late energy.

**Uncertain form:** `clarity` takes plain numbers only. It has no uncertain form and no warning.

### definition

**Sources:** Hak and others 2012, Table I, p. 909 (direct); Goswami 2026, eq. 9 to 11 (direct); method in `docs/methods/clarity.md#definition` (complete).

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**More detail:** Definition is the early energy divided by the total energy: `D = Ee / (Ee + El)`. It lies between 0 and 1. The same toy response as under [clarity](#clarity) gives 0.941, so most of its energy comes early. A definition of 1 means that nothing arrives late. Use an early time of 0.05 s for D50.

**How it fits:** It carries the same information as [clarity](#clarity), as a fraction. Unlike clarity, it does not fail when the late part has no energy.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It divides the early energy by the total energy.

**Uncertain form:** `definition` takes plain numbers only. It has no uncertain form and no warning.

### centre_time

**Sources:** Hak and others 2012, Table I, p. 909 (direct); Masovic 2021, eq. 6.22 (direct); method in `docs/methods/clarity.md#centre_time` (complete).

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**More detail:** The centre time is the centre of mass of the energy in time: `Ts = sum((i / sample_rate) h_i^2) / sum(h_i^2)`. A small value means that the energy arrives early. The toy response of [clarity](#clarity) at 4 Hz gives 0.0794 s. The function scales the samples by the largest one before it squares them, and it adds with a [Kahan sum](https://en.wikipedia.org/wiki/Kahan_summation_algorithm) for accuracy.

**How it fits:** It is the version of [clarity](#clarity) and [definition](#definition) that needs no early time. The first sample must be the direct sound.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Method:** It weights each sample time by the sample energy and divides by the total energy.

**Uncertain form:** `centre_time` takes plain numbers only. It has no uncertain form and no warning.

## Frequency weighting

The A curve removes much of the low-frequency part of a level. The C curve changes the level less. The drawing shows the values that [a_weighting](#a_weighting) and [c_weighting](#c_weighting) return from 20 Hz to 20 kHz.

![Two curves of the correction in dB against frequency from 20 Hz to 20 kHz: the A curve falls to about -50 dB at 20 Hz, and the C curve stays close to 0 dB in the middle of the range.](../images/acoustics-weighting-curves.svg)

### a_weighting

**Sources:** IEC , page 16 of hedegaard1997 (design values and poles); pages 41, 45 and 46 of owusu1976; pages 102 and 105 of magrab1976 (pole values only) (via); method in `docs/methods/weighting.md#a_weighting` (complete).

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**More detail:** The human ear hears low sounds less well than mid sounds. The [A-weighting](https://en.wikipedia.org/wiki/A-weighting) curve models this with four fixed pole frequencies: 20.6, 107.7, 737.9 and 12194 Hz. It is normalized so that the value at 1000 Hz is 0.000344 dB, not exactly 0. At 100 Hz the correction is -19.14 dB, and at 50 Hz it is -30.27 dB. The code evaluates in `f64` and rounds once.

**How it fits:** Use [frequency_weighting](#frequency_weighting) when the weighting is a setting. Add the result to the level of a band, then add the bands with [db_sum](#db_sum). [c_weighting](#c_weighting) is the flatter curve.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard A curve with four fixed pole frequencies.

**Uncertain form:** `a_weighting_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: frequency > 0 Hz; intermediate pole/frequency finite. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: W: f1, f2, f3, f4 (stable-form switches). Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

### c_weighting

**Sources:** IEC , page 16 of hedegaard1997 (design values and poles); pages 41, 45 and 46 of owusu1976; pages 102 and 105 of magrab1976 (pole values only) (via); method in `docs/methods/weighting.md#c_weighting` (complete).

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**More detail:** The C curve is flatter than the [A-weighting](https://en.wikipedia.org/wiki/A-weighting) curve. It uses only the two outer pole frequencies, 20.6 Hz and 12194 Hz. At 100 Hz the correction is -0.30 dB, where A gives -19.14 dB. The value at 1000 Hz is about 0 dB, not exactly 0. Meters use C for peak levels and for noise with much bass.

**How it fits:** [a_weighting](#a_weighting) is the common curve for noise. [frequency_weighting](#frequency_weighting) picks the curve at run time.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Method:** It uses the standard C curve with two fixed pole frequencies.

**Uncertain form:** `c_weighting_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: frequency > 0 Hz; intermediate pole/frequency finite. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: W: f1, f4 (stable-form switches). Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

### frequency_weighting

**Sources:** method in `docs/methods/weighting.md#frequency_weighting` (complete).

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**More detail:** This function is a switch over the [weighting](https://en.wikipedia.org/wiki/Weighting_filter) types. `A` calls [a_weighting](#a_weighting), `C` calls [c_weighting](#c_weighting) and `Z` returns exactly 0 dB at every valid frequency. The frequency must be finite and above 0, also for Z.

**How it fits:** Use it when your user or a setting chooses the weighting. Add the result to each band level before you combine the bands with [db_sum](#db_sum).

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

**Method:** It calls the A function, the C function or returns 0 for Z.

**Uncertain form:** `frequency_weighting_u` takes one measured number (value, std_dev) for each input, in the order of the plain call, and gives the value, its std_dev and an optional warning. Limits that give a near_limit warning: frequency > 0 Hz; A/C limits as above; Z exactly zero. The warning names the input when its nominal value plus or minus 2 std_dev leaves the range. Corners and jumps: W for A/C. Near this place the std_dev is the larger one with a near_limit warning (a corner). When the step of the value is large the output is unavailable, with the reason (a jump).

## Whole tasks in one call

### level_sum_and_distance

**Sources:** method in `docs/methods/whole_task.md#level_sum_and_distance` (complete).

**Available in:** Rust (module `whole_task`; not at the crate root), C (`rm_acoustics_level_sum_and_distance`), WebAssembly (`levelSumAndDistance`), Python (`level_sum_and_distance`), Excel (`LEVEL_SUM_AND_DISTANCE`), Ada (`Db.Level_Sum_And_Distance`), Fortran (`level_sum_and_distance`) and Go (`LevelSumAndDistance`).

**In plain words:** Tells you how loud several machines are together, at a place farther away or closer than where you measured them. One call gives the whole answer in one record.

**More detail:** The sound energy of separate sources adds, so the level of all together at the measuring distance is `10 log10(sum of 10^(L_i / 10))`. A small source in open air spreads its sound over a sphere, so the level falls by `20 log10(distance / reference_distance)`. The record also names the loudest source and says how much the total is above it. Example: levels of 85, 88 and 80 dB at 1 m give 90.20 dB together at 1 m and 70.20 dB at 10 m.

**How it fits:** It joins [db_sum](#db_sum) and [db_from_amplitude_ratio](#db_from_amplitude_ratio). It is not right near a large source (closer than some times its size), in a room (use `room::direct_reverberant_level`), with a reflecting ground, a wall, wind, or air absorption over long distances, and for equal tones that are coherent.

**Inputs:**
- `levels`: sound pressure levels in dB, each one measured alone at `reference_distance`. At least one value. Each value is finite.
- `reference_distance`: distance of the measurement, in m. Finite and greater than 0.
- `distance`: distance where you want the level, in m. Finite and greater than 0.

**Result:** a record with `level_sum` (dB at the reference distance), `attenuation` (dB; below 0 when `distance` is shorter than `reference_distance`), `level` (dB at the distance), `loudest` (index of the largest level, the first if equal) and `above_loudest` (dB).

**It fails when:** an input is empty, not finite, or 0 or less (invalid input, with the name of the input). It also fails when a result is not a finite number (no value).

**Measured input:** C, WebAssembly and Python take plain numbers here. The standard deviation of one level goes to the sum with the weight 10^(L_i/10) / sum of 10^(L_j/10).

**Method:** It adds the energies, then removes the spreading loss of a point source.

**Uncertain form:** `level_sum_and_distance_u` takes one measured number (value, std_dev) for each input and gives each part with its std_dev. All inputs are independent.

## Uncertainty

Each function of the air, decibel and level groups that takes real numbers has an uncertain form. Give one measured number (a value and a standard deviation) for each input, in the order of the plain function. The result has the same value as the plain call, a standard deviation and an optional warning. The plain call does not change.

| Plain call | Uncertain call |
| --- | --- |
| `speed_of_sound_air(293.15)` | `speed_of_sound_air_u(Measured::new(293.15, 0.5)?)` |
| `wavelength(343.0, 1000.0)` | `wavelength_u(Measured::new(343.0, 2.0)?, Measured::exact(1000.0))` |

Functions: `speed_of_sound_air_u`, `air_density_u`, `molar_mass_humid_air_u`, `heat_capacity_ratio_humid_air_u`, `speed_of_sound_humid_air_u`, `humid_air_density_u`, `characteristic_impedance_air_u`, `wavelength_u`, `db_from_power_ratio_u`, `db_from_amplitude_ratio_u`, `power_ratio_from_db_u`, `amplitude_ratio_from_db_u`, `db_difference_u`, `exposure_level_from_leq_u`, `allowed_duration_u` and `dose_to_twa_u`. `band_index` has an integer result and has no uncertain form. Each has a `_propagate` form that takes arrays of values and standard deviations and an optional correlation matrix, and gives the full gradient.

**Limits that give a warning:** a `near_limit` warning names the input when its value plus or minus 2 standard deviations leaves its range: a temperature, pressure, speed, frequency, ratio, duration, exchange rate or dose of 0 or less, a vapour fraction outside 0 to 1, and for `db_difference_u` a total level within 2 standard deviations of the background (the warning names `total`).

**Corners and jumps:** none of these functions has a place where the formula changes, so no output is unavailable. A result whose derivative or standard deviation is not finite is an error.

## Uncertainty of room, partition and weighting functions

The functions of the partition, room and weighting groups that take real numbers have an uncertain form too, with the same rules. A weighting selection (A, C or Z), an integer and the lists of surfaces stay plain.

| Plain call | Uncertain call |
| --- | --- |
| `mass_law_normal(10.0, 500.0, 413.0)` | `mass_law_normal_u(Measured::new(10.0, 0.5)?, Measured::new(500.0, 5.0)?, Measured::new(413.0, 4.0)?)` |
| `a_weighting(1000.0)` | `a_weighting_u(Measured::new(1000.0, 10.0)?)` |

Functions: `mass_law_normal_u`, `mass_law_diffuse_u`, `critical_frequency_u`, `sabine_reverberation_time_u`, `eyring_reverberation_time_u`, `sabine_absorption_area_u`, `eyring_mean_coefficient_u`, `room_constant_u`, `critical_distance_u`, `direct_reverberant_level_u`, `schroeder_frequency_u`, `mode_count_u`, `modal_density_u`, `mean_free_path_u`, `a_weighting_u`, `c_weighting_u` and `frequency_weighting_u`. Each has a `_propagate` form with arrays, an optional correlation matrix and the full gradient.

**Limits that give a warning:** a `near_limit` warning names the input when its value plus or minus 2 standard deviations leaves its range: a positive input of 0 or less, a frequency below 0, a mean or absorption coefficient outside 0 to 1 (below 1 for `room_constant_u`), a Poisson ratio outside 0 to 1 and a limit angle above a right angle. `sabine_absorption_area_u` and `eyring_mean_coefficient_u` warn (the warning names `reverberation_time`) when the target time is within 2 standard deviations of the shortest time that air absorption alone allows.

**Corners and jumps:** the pole joins of the weighting curves, the switch at `a` = 1 of the normal-incidence mass law, the swap of the direct and reverberant energy and the logarithmic form of the Schroeder frequency are smooth: they give no warning and no unavailable output. `mass_law_diffuse_u` has one seam, where the formula clamps the loss to 0 for a tiny angle (the warning names `limit_angle`): a corner gives the result with a standard deviation that includes the step, and a jump gives an error. `eyring_reverberation_time_u` at a mean coefficient of exactly 1 has an infinite slope for that input: with a standard deviation above 0 for it the call gives an error that names the input, and with an exact coefficient it gives the plain value 0 with standard deviation 0.

## Levels of a recording

**In other languages:** Go and Ada have these functions as well as Rust. Python and Perl have all of them, in `f64` and `_f32` forms: the buffers are `array('d')` objects in Python and array references in Perl, and `weighted_energy_accumulate` takes the energy as a one-value array in Python and as a number in Perl (it gives the new energy back). WebAssembly (JavaScript) and Excel have `recording_band_levels`, `recording_total_level`, `recording_level_series` and the parts: `highest_band_index`, `calibration_factor`, `calibration_level_u`, `band_bank_design`, `band_bank_accumulate`, `band_bank_levels` and `weighted_energy_accumulate`. The accumulate calls take the state and the energy and give them back, so the caller can send a recording in parts. The page of each language gives the call and an example. `LoudnessMeter` is in Rust and Go: the Ada `Meter` type is the same idea. The Excel XLL has `highest_band_index`, `calibration_factor`, `calibration_level_u`, `band_bank_design`, `band_bank_accumulate`, `band_bank_levels`, `recording_band_levels`, `weighted_energy_accumulate`, `recording_total_level` and `recording_level_series` as `ACOUSTICS.` functions in capital letters, for example `ACOUSTICS.CALIBRATION_FACTOR`; see `docs/excel-xll.md`.

These functions go from the samples of a recording to levels. Call `recording_band_levels` for the level of each octave or fractional-octave band, `recording_total_level` for one A, C or Z level, and `recording_level_series` for the level against time. The other functions are the stream form for a recording that comes in parts, and the helpers for the calibration. Samples are in the unit that `calibration` turns into pascal. Each function is in `ricemath_acoustics::recording`.

### highest_band_index

**Sources:** method in `docs/methods/recording.md#highest_band_index` (complete).

**In plain words:** Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `fraction`: the band size as a part of an octave (1 is an octave). `sample_rate`: samples per second, in hertz.

**Result:** the highest band number whose upper edge is below half the sample rate. Band 0 is at 1000 Hz.

**It fails when:** `fraction` is 0 or `sample_rate` is not positive and finite (invalid input), or no band fits (no value).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::highest_band_index;
assert_eq!(highest_band_index(1, 48000.0_f64).unwrap(), 4);
```

**Uncertain form:** `highest_band_index` takes plain numbers only. It has no uncertain form and no warning.

### calibration_factor

**Sources:** method in `docs/methods/recording.md#calibration_factor` (complete).

**In plain words:** Tells you the factor that turns your samples into pascal, from a recording of a calibrator.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `samples`: the recording of the calibrator. `known_rms`: its rms pressure in pascal.

**Result:** the factor `c` so that `c` times a sample is in pascal.

**It fails when:** `samples` is empty or not finite, `known_rms` is not positive (invalid input), or all samples are zero (no value).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::calibration_factor;
let c = calibration_factor(&[0.5_f64, -0.5, 0.5, -0.5], 1.0).unwrap();
assert!((c - 2.0).abs() < 1e-15);
```

**Uncertain form:** `calibration_factor` takes plain numbers only. It has no uncertain form and no warning.

### calibration_level_u

**Sources:** method in `docs/methods/recording.md#calibration_level_u` (complete).

**In plain words:** Tells you how many decibels of uncertainty a calibration factor adds to every level.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `calibration`: the factor. `calibration_u`: its standard uncertainty, 0 or more.

**Result:** the standard uncertainty in dB, `20 / ln 10 * u / c` (first order).

**It fails when:** `calibration` is not positive or `calibration_u` is negative (invalid input).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::calibration_level_u;
let u = calibration_level_u(1.0_f64, 0.01).unwrap();
assert!((u - 0.0868589).abs() < 1e-6);
```

**Uncertain form:** `calibration_level_u` takes plain numbers only. It has no uncertain form and no warning.

### band_bank_design

**Sources:** method in `docs/methods/recording.md#band_bank_design` (gap: depends on band_filter, which has no source read).

**In plain words:** Designs the band filters of consecutive bands for a sample rate.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `fraction`, `first_index`: the first band. `order`: 1 to 4 sections for each band. `sample_rate` in hertz. `sos`: room for `bands * order` sections.

**Result:** the number of bands that fit in `sos`.

**It fails when:** `order` is outside 1 to 4, `sos` is too short, or a band is above half the sample rate (invalid input).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::band_bank_design;
let mut sos = [[0.0_f64; 6]; 6];
assert_eq!(band_bank_design(1, 0, 3, 48000.0, &mut sos).unwrap(), 2);
```

**Uncertain form:** `band_bank_design` takes plain numbers only. It has no uncertain form and no warning.

### band_bank_accumulate

**Sources:** method in `docs/methods/recording.md#band_bank_accumulate` (complete).

**In plain words:** Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `order`, `sos` (from `band_bank_design`), `state` (zero at the start, kept between calls), `samples`, `calibration` and `energy` (zero at the start).

**Result:** nothing. `energy` has the sums of squares in pascal squared. Any split into parts gives the same bits as one call.

**It fails when:** `order`, `sos`, `state` or `energy` have a wrong size, or `samples` is not finite (invalid input). A value that overflows gives no value.

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::{band_bank_accumulate, band_bank_design};
let mut sos = [[0.0_f64; 6]; 2];
band_bank_design(1, 0, 2, 48000.0, &mut sos).unwrap();
let (mut state, mut energy) = ([[0.0_f64; 2]; 2], [0.0_f64; 1]);
band_bank_accumulate(2, &sos, &mut state, &[0.0, 1.0, 0.0], 1.0, &mut energy).unwrap();
assert!(energy[0] > 0.0);
```

**Uncertain form:** `band_bank_accumulate` takes plain numbers only. It has no uncertain form and no warning.

### band_bank_levels

**Sources:** method in `docs/methods/recording.md#band_bank_levels` (complete).

**In plain words:** Turns the band energies of a recording into levels in decibels.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `energy`: from `band_bank_accumulate`. `count`: the number of samples. `reference`: reference pressure in pascal.

**Result:** one level in dB for each band, in `out`.

**It fails when:** `energy` is empty, `count` is 0, `reference` is not positive or `out` is too short (invalid input). A band with no energy gives no value.

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::band_bank_levels;
let mut out = [0.0_f64; 1];
band_bank_levels(&[4.0], 4, 1.0, &mut out).unwrap();
assert_eq!(out[0], 0.0);
```

**Uncertain form:** `band_bank_levels` takes plain numbers only. It has no uncertain form and no warning.

### recording_band_levels

**Sources:** method in `docs/methods/recording.md#recording_band_levels` (gap: depends on band_filter, which has no source read).

**In plain words:** Tells you the level of each octave or fractional-octave band of a recording, in one call.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `fraction`, `first_index`, `order` (3 or 4 is usual), `samples`, a `Setup` with `sample_rate`, `calibration` (1 if the samples are in pascal) and `reference` (0.00002 Pa usual), then work memory `sos` and `state` of `bands * order` entries and `out` with one slot for each band.

**Result:** the equivalent level of each band in dB, in `out`.

**It fails when:** an argument is invalid, including a band above half the sample rate (invalid input), or a band has no energy (no value).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::{Setup, recording_band_levels};
let fs = 48000.0_f64;
let x: Vec<f64> = (0..48000)
    .map(|n| (2.0 * core::f64::consts::PI * 1000.0 * n as f64 / fs).sin())
    .collect();
let (mut sos, mut state, mut out) = ([[0.0; 6]; 3], [[0.0; 2]; 3], [0.0; 1]);
let setup = Setup { sample_rate: fs, calibration: 1.0, reference: 1.0 };
recording_band_levels(1, 0, 3, &x, setup, &mut sos, &mut state, &mut out).unwrap();
assert!((out[0] + 3.0103).abs() < 0.01);
```

**Uncertain form:** `recording_band_levels` takes plain numbers only. It has no uncertain form and no warning.

### weighted_energy_accumulate

**Sources:** method in `docs/methods/recording.md#weighted_energy_accumulate` (complete).

**In plain words:** Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `sos`: the weighting sections, or none for Z. `state`, `samples`, `calibration`, and `energy` (zero at the start).

**Result:** nothing. `energy` grows by the sum of squares in pascal squared, in sample order.

**It fails when:** `state` is too short, `samples` is not finite or `calibration` is not positive (invalid input). Overflow gives no value.

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::recording::weighted_energy_accumulate;
let mut e = 0.0_f64;
weighted_energy_accumulate(&[], &mut [], &[3.0, 4.0], 1.0, &mut e).unwrap();
assert_eq!(e, 25.0);
```

**Uncertain form:** `weighted_energy_accumulate` takes plain numbers only. It has no uncertain form and no warning.

### recording_total_level

**Sources:** method in `docs/methods/recording.md#recording_total_level` (complete).

**In plain words:** Tells you the total A, C or Z level of a recording, in one call.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `weighting`, `samples`, a `Setup`, and work memory `sos` and `state` of at least 3 entries.

**Result:** the equivalent level in dB.

**It fails when:** an argument is invalid (invalid input), or the recording has no energy (no value).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::{Weighting, recording::{Setup, recording_total_level}};
let (mut sos, mut state) = ([[0.0_f64; 6]; 3], [[0.0_f64; 2]; 3]);
let setup = Setup { sample_rate: 48000.0, calibration: 1.0, reference: 1.0 };
let l = recording_total_level(Weighting::Z, &[1.0; 8], setup, &mut sos, &mut state).unwrap();
assert_eq!(l, 0.0);
```

**Uncertain form:** `recording_total_level` takes plain numbers only. It has no uncertain form and no warning.

### recording_level_series

**Sources:** method in `docs/methods/recording.md#recording_level_series` (complete).

**In plain words:** Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting.

**More detail:** The level is `10 log10(mean square / reference squared)` of the calibrated samples after the filter. The band filters are Butterworth band-pass filters from [band_filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the base-10 octave ratio.

**How it fits:** See the other functions of this group; the plain call comes first and the stream form is for recordings in parts.

**Inputs:** `weighting`, `samples`, a `Setup`, `time_constant` (0.125 s Fast, 1 s Slow), work memory `sos` and `state`, and `out` with one slot for each sample.

**Result:** one level in dB for each sample, in `out`. Silence at the start gives negative infinity.

**It fails when:** an argument is invalid (invalid input), or a value overflows (no value).

**Method:** Derived from the definition of the level; no other source was read.

**Example:**

```rust
use ricemath_acoustics::{Weighting, levels::TIME_CONSTANT_FAST};
use ricemath_acoustics::recording::{Setup, recording_level_series};
let (mut sos, mut state, mut out) = ([[0.0_f64; 6]; 3], [[0.0_f64; 2]; 3], [0.0_f64; 4]);
let setup = Setup { sample_rate: 8000.0, calibration: 1.0, reference: 1.0 };
recording_level_series(Weighting::Z, &[1.0; 4], setup, TIME_CONSTANT_FAST, &mut sos, &mut state, &mut out).unwrap();
assert!(out[3] > out[0] && out[3] < 0.0);
```

**Uncertain form:** `recording_level_series` takes plain numbers only. It has no uncertain form and no warning.

## Programme loudness

**In other languages:** Go and Ada have these functions as well as Rust. Python and Perl have `programme_loudness` and all the steps, in `f64` and `_f32` forms; they call the C library. WebAssembly (JavaScript) and Excel have `programme_loudness` and all the steps: `channel_weights`, `k_weighting_design`, `segment_length`, `segment_powers`, `loudness_from_power`, `loudness_from_power_u`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series` and `integrated_loudness`. In these two languages the stream form is a call that takes the state and gives it back (`segment_powers` gives the powers, then the new state). `LoudnessMeter` is not in them: the caller keeps the state. The page of each language gives the call and an example. `LoudnessMeter` is in Rust and Go: the Ada `Meter` type is the same idea. The Excel XLL has `channel_weights`, `k_weighting_design`, `segment_length`, `segment_powers`, `loudness_from_power`, `loudness_from_power_u`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `integrated_loudness` and `programme_loudness` as `ACOUSTICS.` functions in capital letters, for example `ACOUSTICS.CALIBRATION_FACTOR`; see `docs/excel-xll.md`.

These functions give the loudness of a sound programme (music, speech, a film) in LKFS, the same unit as LUFS. Call `programme_loudness` for the gated loudness of a whole programme in one call. The other functions are the steps of it: the filter, the weights of the channels, the powers of the 100 ms segments, and the momentary (400 ms) and short-term (3 s) loudness. `LoudnessMeter` is the stream form with a fixed memory for a programme that comes in pieces. The true-peak level and the loudness range are not in this group. Each function is in `ricemath_acoustics::loudness`. The library is not certified for any standard.

### programme_loudness

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#programme_loudness` (complete).

**In plain words:** Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `channels`: one slice of samples for each channel, in the order of the layout. `layout`: `Layout::Mono`, `Stereo` or `Surround51`. `sample_rate`: samples per second. `segments`: your work memory, at least one value for each 100 ms of the programme.

**Result:** the loudness in LKFS.

**It fails when:** the number of channels differs from the layout, an input is invalid (invalid input), or the programme is silent, shorter than 400 ms or below the gate (no value).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::{programme_loudness, Layout};
let x: Vec<f64> = (0..96000).map(|i| (2.0 * std::f64::consts::PI * 997.0 * f64::from(i) / 48000.0).sin()).collect();
let mut work = [0.0_f64; 32];
let l = programme_loudness(&[&x[..]], Layout::Mono, 48000.0, &mut work).unwrap();
assert!((l + 3.01).abs() < 0.01);
```

**Uncertain form:** `programme_loudness` takes plain numbers only. It has no uncertain form and no warning.

### channel_weights

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#channel_weights` (complete).

**In plain words:** Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `layout` and `weights`, the memory that gets the weights (6 values are enough).

**Result:** the number of channels, and the weights in `weights`.

**It fails when:** `weights` is too short (invalid input).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::{channel_weights, Layout};
let mut w = [0.0_f64; 6];
assert_eq!(channel_weights(Layout::Surround51, &mut w).unwrap(), 6);
assert!((w[4] - 1.41).abs() < 1e-15);
```

**Uncertain form:** `channel_weights` takes plain numbers only. It has no uncertain form and no warning.

### k_weighting_design

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#k_weighting_design` (complete).

**In plain words:** Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `sample_rate`: samples per second. At 48000 Hz the sections are the values of the standard. At another rate the response is the same as at 48 kHz: the poles are exact and the numerator is a three-point fit (our choice). The largest error is 0.025 dB at 8000 Hz and 0.24 dB at 4000 Hz. Below 4000 Hz the filter is less exact. Below about 100 Hz it is not usable, because the high-pass is near half the rate.

**Result:** two sections `[b0, b1, b2, 1, a1, a2]`.

**It fails when:** `sample_rate` is not positive and finite (invalid input).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::k_weighting_design;
let sos = k_weighting_design(48000.0_f64).unwrap();
assert!((sos[1][4] + 1.99004745483398).abs() < 1e-14);
```

**Uncertain form:** `k_weighting_design` takes plain numbers only. It has no uncertain form and no warning.

### segment_length

**Sources:** method in `docs/methods/loudness.md#segment_length` (complete).

**In plain words:** Tells you how many samples are in a segment of 100 ms.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `sample_rate`: samples per second, 5 Hz to 2e9 Hz.

**Result:** the number of samples (the rate times 0.1, rounded).

**It fails when:** `sample_rate` is outside the range (invalid input).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::segment_length;
assert_eq!(segment_length(48000.0_f64).unwrap(), 4800);
```

**Uncertain form:** `segment_length` takes plain numbers only. It has no uncertain form and no warning.

### segment_powers

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#segment_powers` (complete).

**In plain words:** Tells you the weighted mean power of each 100 ms segment of the filtered channels.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `channels`, `weights` (one for each channel), `sample_rate`, `state` (the filter memory, start with zeros) and `out`, one slot for each segment.

**Result:** the number of segments, and their powers in `out`.

**It fails when:** an input is invalid (invalid input), or there is less than one segment (no value).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::segment_powers;
let x = [0.0_f64; 9600];
let mut state = [[[0.0_f64; 2]; 2]; 1];
let mut out = [0.0_f64; 2];
assert_eq!(segment_powers(&[&x[..]], &[1.0], 48000.0, &mut state, &mut out).unwrap(), 2);
```

**Uncertain form:** `segment_powers` takes plain numbers only. It has no uncertain form and no warning.

### loudness_from_power

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#loudness_from_power` (complete).

**In plain words:** Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `power`: the weighted sum of the mean squares of the filtered channels.

**Result:** the loudness in LKFS.

**It fails when:** `power` is negative or not finite (invalid input), or 0 (no value).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::loudness_from_power;
assert!((loudness_from_power(0.5_f64).unwrap() + 3.701).abs() < 1e-3);
```

**Uncertain form:** `loudness_from_power` takes plain numbers only. It has no uncertain form and no warning.

### loudness_from_power_u

**Sources:** same as [loudness_from_power](#loudness_from_power).

**In plain words:** Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `power` and `power_u`, its standard uncertainty (first order).

**Result:** the uncertainty in LKFS.

**It fails when:** `power` is not positive or `power_u` is negative (invalid input).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::loudness_from_power_u;
assert!((loudness_from_power_u(1.0_f64, 0.1).unwrap() - 0.434294).abs() < 1e-6);
```

**Uncertain form:** `loudness_from_power_u` takes plain numbers only. It has no uncertain form and no warning.

### windowed_loudness

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#windowed_loudness` (complete).

**In plain words:** Tells you the loudness of each window of successive segments.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `segments`, `window` (the number of segments) and `out`.

**Result:** the number of values, and the loudness of each window in `out` (negative infinity for silence).

**It fails when:** `window` is 0, a segment is negative, or `out` is too short (invalid input); fewer segments than the window (no value).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::windowed_loudness;
let mut out = [0.0_f64; 3];
assert_eq!(windowed_loudness(&[1.0_f64, 1.0, 1.0, 1.0], 2, &mut out).unwrap(), 3);
```

**Uncertain form:** `windowed_loudness` takes plain numbers only. It has no uncertain form and no warning.

### momentary_loudness_series

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#momentary_loudness_series` (complete).

**In plain words:** Tells you the momentary loudness (the last 400 ms) at each segment.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::momentary_loudness_series;
let mut out = [0.0_f64; 1];
assert_eq!(momentary_loudness_series(&[1.0_f64; 4], &mut out).unwrap(), 1);
```

**Uncertain form:** `momentary_loudness_series` takes plain numbers only. It has no uncertain form and no warning.

### short_term_loudness_series

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#short_term_loudness_series` (complete).

**In plain words:** Tells you the short-term loudness (the last 3 s) at each segment.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::short_term_loudness_series;
let mut out = [0.0_f64; 1];
assert_eq!(short_term_loudness_series(&[1.0_f64; 30], &mut out).unwrap(), 1);
```

**Uncertain form:** `short_term_loudness_series` takes plain numbers only. It has no uncertain form and no warning.

### integrated_loudness

**Sources:** ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (direct); method in `docs/methods/loudness.md#integrated_loudness` (complete).

**In plain words:** Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out.

**More detail:** The loudness of a block is `-0.691 + 10 log10(sum of G times mean square)` of the K-weighted channels, in LKFS. Blocks have 400 ms and overlap by 75 percent; the programme is gated at -70 LKFS and then 10 LU below the kept blocks, and the powers (not the levels) are averaged. The facts are from Recommendation ITU-R BS.1770-6 in our words.

**How it fits:** See the other functions of this group; the plain call `programme_loudness` comes first and the steps and the stream form come after it.

**Inputs:** `segments`: the powers from `segment_powers`.

**Result:** the loudness in LKFS.

**It fails when:** a segment is negative or not finite (invalid input); fewer than 4 segments or no block above the gate (no value).

**Method:** The facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; the 100 ms segments are our design.

**Example:**

```rust
use ricemath_acoustics::loudness::integrated_loudness;
assert!((integrated_loudness(&[0.01_f64; 6]).unwrap() + 20.691).abs() < 1e-12);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Uncertain form:** `integrated_loudness` takes plain numbers only. It has no uncertain form and no warning.

