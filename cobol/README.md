# ricemath-acoustics for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-acoustics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-acoustics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-acoustics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-acoustics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-acoustics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-acoustics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-acoustics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-acoustics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-acoustics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-acoustics/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-acoustics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-acoustics/blob/main/cobol/README.md)

This library does sound math for your GnuCOBOL programs. Examples are the total level of several noise sources, the echo time of a room, octave band frequencies and the sound that a wall stops.

Your program calls the C library with `CALL`. Two copybooks give you the structs, the status codes and the constants.

## Install

You need GnuCOBOL (`cobc`; tested with 3.2), a C compiler and Rust (`cargo`).

```sh
git clone https://github.com/ricemath/ricemath-acoustics
cd ricemath-acoustics
cargo build --release -p ricemath-acoustics-capi
```

Then compile your program. Run this from the folder `ricemath-acoustics`:

```sh
cobc -x -fstatic-call -fno-gen-c-decl-static-call \
  -A "-include ricemath_acoustics.h -I$PWD/capi/include -Wno-incompatible-pointer-types" \
  -I cobol/copy cobol/examples/example.cob target/release/libricemath_acoustics_capi.a \
  -ldl -lpthread -lm -o example
./example
```

Use all of these options. Without the header, GnuCOBOL passes a COMP-1 value in the wrong way, and the result is wrong with no message.

To use the shared library, replace `target/release/libricemath_acoustics_capi.a -ldl -lpthread -lm` with `-L target/release -lricemath_acoustics_capi`. Set `LD_LIBRARY_PATH=target/release` when you run the program.

## Example

<!-- source of cobol/examples/example.cob -->
```cobol
      *> The sound level of two sources and the echo time of a room.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. example.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-constants.cpy".
       COPY "ricemath-types.cpy".
       01  LEVELS.
           05  LEVEL-DB        COMP-2 OCCURS 2.
       01  LEVEL-COUNT         BINARY-DOUBLE UNSIGNED VALUE 2.
       01  TOTAL-DB            COMP-2.
       01  ROOM-VOLUME         COMP-2.
       01  ABSORPTION          COMP-2.
       01  SOUND-SPEED         COMP-2.
       01  AIR-LOSS            COMP-2.
       01  ECHO-TIME           COMP-2.
       01  RESULT-CODE         BINARY-LONG SIGNED.
       01  SHOWN               PIC ZZ9.99.
       01  SHOWN-CODE          PIC ZZZ9.
       01  REASON-TEXT         PIC X(128).
       PROCEDURE DIVISION.
           MOVE 80 TO LEVEL-DB(1)
           MOVE 80 TO LEVEL-DB(2)
           CALL "rm_acoustics_db_sum" USING
               BY REFERENCE LEVELS
               BY VALUE LEVEL-COUNT
               BY REFERENCE TOTAL-DB
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE TOTAL-DB TO SHOWN
           DISPLAY "Two sources of 80 dB: " FUNCTION TRIM(SHOWN) " dB"

           MOVE 200 TO ROOM-VOLUME
           MOVE 40 TO ABSORPTION
           MOVE 343 TO SOUND-SPEED
           MOVE 0 TO AIR-LOSS
           CALL "rm_acoustics_sabine_reverberation_time" USING
               BY VALUE ROOM-VOLUME ABSORPTION SOUND-SPEED AIR-LOSS
               BY REFERENCE ECHO-TIME
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE ECHO-TIME TO SHOWN
           DISPLAY "Reverberation time: " FUNCTION TRIM(SHOWN) " s"

      *>   A room volume below zero is rejected. The program goes on.
           MOVE -1 TO ROOM-VOLUME
           CALL "rm_acoustics_sabine_reverberation_time" USING
               BY VALUE ROOM-VOLUME ABSORPTION SOUND-SPEED AIR-LOSS
               BY REFERENCE ECHO-TIME
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           MOVE RESULT-CODE TO SHOWN-CODE
           MOVE SPACES TO REASON-TEXT
           UNSTRING RM-DETAIL-REASON DELIMITED BY LOW-VALUE
               INTO REASON-TEXT
           DISPLAY "Status " FUNCTION TRIM(SHOWN-CODE) ": "
               FUNCTION TRIM(REASON-TEXT)
           STOP RUN.

       CHECK-RESULT.
           IF RESULT-CODE NOT = RM-ACOUSTICS-OK
               MOVE RESULT-CODE TO SHOWN-CODE
               DISPLAY "Error " SHOWN-CODE
               STOP RUN RETURNING 1
           END-IF.
```

It prints:

<!-- expected output of cobol/examples/example.cob -->
```text
Two sources of 80 dB: 83.01 dB
Reverberation time: 0.80 s
Status 257: must be finite and greater than 0
```

## Example of the recording and loudness calls

This program gets a calibration factor and a loudness. Both are in the list of functions below.

<!-- source of cobol/examples/example_recording.cob -->
```cobol
      *> The calibration factor of a recording and a loudness.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. example_recording.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-constants.cpy".
       COPY "ricemath-types.cpy".
       01  SAMPLES.
           05  SAMPLE-PA       COMP-2 OCCURS 4.
       01  SAMPLE-COUNT        BINARY-DOUBLE UNSIGNED VALUE 4.
       01  KNOWN-RMS           COMP-2.
       01  FACTOR              COMP-2.
       01  POWER-IN            COMP-2.
       01  LOUDNESS            COMP-2.
       01  RESULT-CODE         BINARY-LONG SIGNED.
       01  SHOWN               PIC -9.99.
       01  SHOWN-CODE          PIC ZZZ9.
       PROCEDURE DIVISION.
           MOVE 0.5 TO SAMPLE-PA(1)
           MOVE -0.5 TO SAMPLE-PA(2)
           MOVE 0.5 TO SAMPLE-PA(3)
           MOVE -0.5 TO SAMPLE-PA(4)
           MOVE 1 TO KNOWN-RMS
           CALL "rm_acoustics_calibration_factor" USING
               BY REFERENCE SAMPLES
               BY VALUE SAMPLE-COUNT KNOWN-RMS
               BY REFERENCE FACTOR
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE FACTOR TO SHOWN
           DISPLAY "Calibration factor: " FUNCTION TRIM(SHOWN)

           MOVE 1 TO POWER-IN
           CALL "rm_acoustics_loudness_from_power" USING
               BY VALUE POWER-IN
               BY REFERENCE LOUDNESS
               BY REFERENCE RM-ACOUSTICS-ERROR-DETAIL
               RETURNING RESULT-CODE
           END-CALL
           PERFORM CHECK-RESULT
           MOVE LOUDNESS TO SHOWN
           DISPLAY "Loudness: " FUNCTION TRIM(SHOWN)
           STOP RUN.

       CHECK-RESULT.
           IF RESULT-CODE NOT = RM-ACOUSTICS-OK
               MOVE RESULT-CODE TO SHOWN-CODE
               DISPLAY "Error " SHOWN-CODE
               STOP RUN RETURNING 1
           END-IF.
```

It prints:

<!-- expected output of cobol/examples/example_recording.cob -->
```text
Calibration factor: 2.00
Loudness: -0.69
```

## How to pass values

| C type | COBOL type |
|---|---|
| `double` | COMP-2 |
| `float` | COMP-1 |
| `size_t`, `uint64_t` | BINARY-DOUBLE UNSIGNED |
| `int32_t` | BINARY-LONG SIGNED |
| `uint32_t` | BINARY-LONG UNSIGNED |

- A single input number is passed BY VALUE.
- A table and a result are passed BY REFERENCE.
- The status is in the `RETURNING` item, a BINARY-LONG SIGNED.
- A length is the number of items in the table. For `sos` it is the number of rows of 6 numbers. For `state` it is the number of rows of 2 numbers.
- Put `COPY "ricemath-constants.cpy".` and `COPY "ricemath-types.cpy".` in WORKING-STORAGE.

No function takes a callback. You can call every function of the header from COBOL.

## How to read an error

A status of 0 (`RM-ACOUSTICS-OK`) means success. Any other status means that there is no result. The program goes on; the library does not stop it.

The status is `kind + 256 * (position + 1)`. The position counts the C arguments from 0. To get the kind alone, call `rm_acoustics_error_kind`.

| Kind | Constant | Meaning |
|---|---|---|
| 1 | RM-ACOUSTICS-INVALID-INPUT | An input is wrong. |
| 2 | RM-ACOUSTICS-NO-VALUE | There is no result for these inputs. |
| 3 | RM-ACOUSTICS-NULL-POINTER | A required argument is missing. |
| 4 | RM-ACOUSTICS-PANIC | A fault inside the library. |
| 5 | RM-ACOUSTICS-UNKNOWN-ERROR | An error with no other kind. |

`RM-ACOUSTICS-ERROR-DETAIL` gives more. `RM-DETAIL-FIELD` names the wrong input and `RM-DETAIL-REASON` says why. These texts end at the first LOW-VALUE byte.

Three more functions have no status:

- `rm_acoustics_error_kind` takes a status BY VALUE and returns its kind.
- `rm_acoustics_error_kind_name` takes a status BY VALUE and returns a pointer (USAGE POINTER) to its name.
- `rm_acoustics_version` returns a pointer to the version text.

## Measured inputs and uncertainty notes

Plain calls do not change. Their types, result bits and error messages stay as they are. This section adds a second way to call each function that has real inputs: a paired call with a standard deviation for each input.

Add two copybooks to your program. The copybook `ricemath-measured-data.cpy` goes in WORKING-STORAGE. The copybook `ricemath-measured.cpy` goes at the end of the PROCEDURE DIVISION, after `STOP RUN`. It holds one paragraph for each function, named `<FUNCTION>-U`, for example `SPEED-OF-SOUND-AIR-U`. The copybooks use free format: they start with `>>SOURCE FORMAT IS FREE` and end with `>>SOURCE FORMAT IS FIXED`, so you can use them in a fixed-format program too.

To make a paired call:

1. Put the values in `RM-U-VALUE(1)`, `RM-U-VALUE(2)` and on, in the order of the plain call.
2. Put the standard deviations in `RM-U-STD-DEV(1)` and on. Use 0 for an exact input.
3. Optional: for linked inputs, fill `RM-U-CORR` (row-major, n times n items, item (i-1)*n+j) and set `RM-U-CORR-PTR` to `ADDRESS OF RM-U-CORRELATION`. Without it, the inputs are independent.
4. `PERFORM <FUNCTION>-U`. The paragraph passes the arrays by reference to the C function `rm_acoustics_<function>_propagate`.

The result is in `RM-U-OUT-VALUE` and `RM-U-OUT-STD-DEV`. The partial derivatives are in `RM-U-GRAD(1)` and on. The status is `RM-U-STATUS`. For a function with a mode input, such as `frequency_weighting`, put the mode in `RM-U-INT-1`.

The status is 0 for a result. A status with kind 16 (`RM-U-BAD-STD-DEV`) means that a standard deviation is negative, infinite or NaN; the position in the status names the input (status = kind + 256 * position). Kind 17 (`RM-U-BAD-CORRELATION`) means a bad correlation matrix. Kind 18 (`RM-U-ALL-UNAVAILABLE`) means that every output is unavailable. A bad nominal input gives the same status and reason as the plain call.

A result can carry a note. After the call, `RM-U-NOTE-KIND` is 0 (no note), 1 (`RM-U-NOTE-NEAR-LIMIT`: the result is complete, but the interval of two standard deviations leaves the range of an input, or the point is near a seam) or 2 (unavailable). `RM-U-INPUT-NAME` names the affected input, and `RM-U-NOTE-TEXT` holds the text of the C call `rm_acoustics_note_text`. Always read the note, also when the status is 0.

Compile it with the options of the plain example, and use the header `ricemath_acoustics_uncertain.h` in place of `ricemath_acoustics.h`.

<!-- source of cobol/examples/example_measured.cob -->
```cobol
>>SOURCE FORMAT IS FREE
*> The speed of sound with a measured temperature, and the note of a wide interval.
IDENTIFICATION DIVISION.
PROGRAM-ID. example-measured.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-constants.cpy".
COPY "ricemath-types.cpy".
COPY "ricemath-measured-data.cpy".
01  SHOWN               PIC ZZZ9.99.
01  SHOWN-KIND          PIC 9.
PROCEDURE DIVISION.
    *> The first call: 293.15 K, standard deviation 0.5 K. No note.
    MOVE 293.15 TO RM-U-VALUE(1)
    MOVE 0.5 TO RM-U-STD-DEV(1)
    PERFORM SPEED-OF-SOUND-AIR-U
    PERFORM CHECK-STATUS
    MOVE RM-U-OUT-VALUE TO SHOWN
    DISPLAY "Speed of sound: " FUNCTION TRIM(SHOWN) " m/s"
    MOVE RM-U-OUT-STD-DEV TO SHOWN
    DISPLAY "Standard deviation: " FUNCTION TRIM(SHOWN) " m/s"
    MOVE RM-U-NOTE-KIND TO SHOWN-KIND
    DISPLAY "Note kind: " SHOWN-KIND

    *> The second call: the interval of two standard deviations leaves the range.
    MOVE 200 TO RM-U-STD-DEV(1)
    PERFORM SPEED-OF-SOUND-AIR-U
    PERFORM CHECK-STATUS
    MOVE RM-U-OUT-VALUE TO SHOWN
    DISPLAY "Speed of sound: " FUNCTION TRIM(SHOWN) " m/s"
    DISPLAY "Note: " FUNCTION TRIM(RM-U-NOTE-TEXT)
        " (input " FUNCTION TRIM(RM-U-INPUT-NAME) ")"
    STOP RUN.

CHECK-STATUS.
    IF RM-U-STATUS NOT = RM-ACOUSTICS-OK
        DISPLAY "Error " RM-U-STATUS
        STOP RUN RETURNING 1
    END-IF.

COPY "ricemath-measured.cpy".
```

It prints:

<!-- expected output of cobol/examples/example_measured.cob -->
```text
Speed of sound: 343.23 m/s
Standard deviation: 0.29 m/s
Note kind: 0
Speed of sound: 343.23 m/s
Note: near_limit (input temperature)
```

## Functions

### speed_of_sound_air

**In plain words:** Tells you how fast sound moves through dry air at a given temperature. You need it to find wavelengths or echo delays.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0. Add 273.15 to a Celsius value.

**Result:** speed of sound in metres per second (m/s).

**It fails when:** the temperature is not a finite number or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_speed_of_sound_air` and `rm_acoustics_speed_of_sound_air_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `temperature` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### air_density

**In plain words:** Tells you how heavy a cubic metre of dry air is, when you know the temperature and the pressure. You need it for impedance and for sound models.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0. Do not use gauge pressure.

**Result:** density in kilograms per cubic metre (kg/m^3).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_air_density` and `rm_acoustics_air_density_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `temperature` | BY VALUE | COMP-2 |
| `pressure` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### characteristic_impedance_air

**In plain words:** Tells you how much the air resists a sound wave. You need it when you compare sound in air with sound in a wall or a device.

**Inputs:**
- `temperature`: air temperature in kelvin (K). Finite and greater than 0.
- `pressure`: absolute air pressure in pascal (Pa). Finite and greater than 0.

**Result:** impedance in rayl (Pa s/m).

**It fails when:** the temperature or the pressure is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_characteristic_impedance_air` and `rm_acoustics_characteristic_impedance_air_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `temperature` | BY VALUE | COMP-2 |
| `pressure` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### wavelength

**In plain words:** Tells you how long one sound wave is, when you know the speed of sound and the frequency. You need it to size absorbers and to find where room problems start.

**Inputs:**
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.

**Result:** wavelength in metres (m) when the inputs are in m/s and Hz.

**It fails when:** the speed or the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_wavelength` and `rm_acoustics_wavelength_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `speed` | BY VALUE | COMP-2 |
| `frequency` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### exact_centre_frequency

**In plain words:** Tells you the exact middle frequency of one band, for example one third-octave band. You need it to label the bands of a spectrum.

**Inputs:**
- `fraction`: the band size as a part of an octave. 1 is an octave, 3 is a third octave. A whole number of 1 or more.
- `index`: the band number. Any whole number. Band 0 is at or near 1000 Hz.

**Result:** the exact centre frequency in Hz.

**It fails when:** `fraction` is 0 (invalid input). It also fails when the frequency is not finite or is too small for the float type (no value).

**Call:** `rm_acoustics_exact_centre_frequency` and `rm_acoustics_exact_centre_frequency_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `index` | BY VALUE | BINARY-LONG SIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_edges

**In plain words:** Tells you the lowest frequency, the middle frequency and the highest frequency of one band. You need it to know which sounds a band covers.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `index`: the band number. Any whole number.

**Result:** a band with three values in Hz: `lower`, `centre` and `upper`.

**It fails when:** `fraction` is 0 (invalid input). It also fails when one value is not finite or is too small for the float type (no value).

**Call:** `rm_acoustics_band_edges` and `rm_acoustics_band_edges_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `index` | BY VALUE | BINARY-LONG SIGNED |
| `out` | BY REFERENCE | RM-ACOUSTICS-BAND |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_index

**In plain words:** Tells you which band a frequency is in. You need it to sort measured frequencies into bands.

**Inputs:**
- `fraction`: the band size as a part of an octave. A whole number of 1 or more.
- `frequency`: the frequency in Hz. Finite and greater than 0.

**Result:** the band number, a whole number.

**It fails when:** `fraction` is 0, or the frequency is not finite or is 0 or less (invalid input). It also fails when the band number does not fit in a 32-bit whole number or an edge is not usable (no value).

**Call:** `rm_acoustics_band_index` and `rm_acoustics_band_index_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `frequency` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | BINARY-LONG SIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### db_from_power_ratio

**In plain words:** Turns a power ratio into decibels. You need it when you compare two powers, for example the power after and before an amplifier.

**Inputs:**
- `ratio`: power divided by the reference power. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Call:** `rm_acoustics_db_from_power_ratio` and `rm_acoustics_db_from_power_ratio_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `ratio` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### db_from_amplitude_ratio

**In plain words:** Turns a pressure ratio or a voltage ratio into decibels. You need it to show a sound pressure as a level.

**Inputs:**
- `ratio`: amplitude divided by the reference amplitude. No unit. Finite and 0 or more. 0 gives no value.

**Result:** the level in dB.

**It fails when:** the ratio is negative or not finite (invalid input). It also fails when the ratio is 0 (no value).

**Call:** `rm_acoustics_db_from_amplitude_ratio` and `rm_acoustics_db_from_amplitude_ratio_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `ratio` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### power_ratio_from_db

**In plain words:** Turns decibels back into a power ratio. You need it when you must work with real power values again.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the power ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Call:** `rm_acoustics_power_ratio_from_db` and `rm_acoustics_power_ratio_from_db_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `level` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### amplitude_ratio_from_db

**In plain words:** Turns decibels back into a pressure ratio or a voltage ratio. You need it to find a pressure from a level.

**Inputs:**
- `level`: a level in dB. Finite. A negative level is allowed.

**Result:** the amplitude ratio, no unit.

**It fails when:** the level is not finite (invalid input). It also fails when the ratio is too large for the float type (no value).

**Call:** `rm_acoustics_amplitude_ratio_from_db` and `rm_acoustics_amplitude_ratio_from_db_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `level` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### db_sum

**In plain words:** Tells you the total level of several sounds that play at the same time. Two equal sounds of 60 dB give 63 dB, not 120 dB.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite. A negative level is allowed.

**Result:** the total level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_db_sum` and `rm_acoustics_db_sum_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### db_mean

**In plain words:** Tells you the average level of several sounds of equal length. It is not the plain average of the dB numbers.

**Inputs:**
- `levels`: a list of levels in dB with the same reference. At least one value. Each value is finite.

**Result:** the mean level in dB.

**It fails when:** the list is empty or has a value that is not finite (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_db_mean` and `rm_acoustics_db_mean_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### db_difference

**In plain words:** Tells you the level of a sound source when you know the total level and the level of the background noise. You need it to remove the noise from a measurement.

**Inputs:**
- `total`: the level of source and background together, in dB. Finite.
- `background`: the level of the background alone, in dB. Finite. It must be lower than `total`.

**Result:** the level of the source alone, in dB.

**It fails when:** an input is not finite (invalid input). It also fails when `total` is not greater than `background` (no value).

**Call:** `rm_acoustics_db_difference` and `rm_acoustics_db_difference_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `total` | BY VALUE | COMP-2 |
| `background` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### schroeder_decay

**In plain words:** Turns the response of a room into a decay curve. The curve shows how the sound energy falls with time. You need it to see the echo of a room.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. At least one value is not 0. The first sample is the direct sound.
- `out`: an empty list for the result. It must be as long as `impulse` or longer.

**Result:** nothing is returned. The curve is written in `out`, in dB. It starts at 0 dB and does not rise.

**It fails when:** `impulse` is empty or has a value that is not finite, or `out` is too short (invalid input). It also fails when all samples are 0 (no value).

**Call:** `rm_acoustics_schroeder_decay` and `rm_acoustics_schroeder_decay_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### decay_time

**In plain words:** Tells you the reverberation time of a room from its measured impulse response. You choose a standard part of the decay curve: EDT, T20 or T30.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `range`: `EarlyDecay` (0 to -10 dB), `T20` (-5 to -25 dB) or `T30` (-5 to -35 dB).
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, or `scratch` is too short (invalid input). It also fails when all samples are 0, the curve does not reach the end of the range, fewer than two samples are in the range, or the slope does not fall (no value).

**Call:** `rm_acoustics_decay_time` and `rm_acoustics_decay_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `range` | BY VALUE | BINARY-LONG SIGNED |
| `scratch` | BY REFERENCE | COMP-2 table |
| `scratch_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### decay_time_between

**In plain words:** Tells you the reverberation time of a room from its impulse response, for a range of levels that you choose. Use it when EDT, T20 and T30 do not fit.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `start_db`: the level where the fit starts, in dB. Finite and 0 or less.
- `end_db`: the level where the fit ends, in dB. Finite and lower than `start_db`.
- `scratch`: a working list. It must be as long as `impulse` or longer.

**Result:** the reverberation time in seconds.

**It fails when:** `impulse` is empty or not finite, `sample_rate` is not finite or is 0 or less, `scratch` is too short, a level is not finite, `start_db` is above 0, or `end_db` is not below `start_db` (invalid input). It also fails when all samples are 0, the curve does not reach `end_db`, fewer than two samples are in the range, or the slope does not fall (no value).

**Call:** `rm_acoustics_decay_time_between` and `rm_acoustics_decay_time_between_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `start_db` | BY VALUE | COMP-2 |
| `end_db` | BY VALUE | COMP-2 |
| `scratch` | BY REFERENCE | COMP-2 table |
| `scratch_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### equivalent_level

**In plain words:** Tells you the steady level that has the same energy as a sound that changes. Use it to give one number for a noisy hour.

**Inputs:**
- `pressures`: sound pressure samples, equally spaced in time, in the same unit as `reference` (for example Pa). At least one value. Each value is finite. A negative sample is allowed.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the level (Leq) in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Call:** `rm_acoustics_equivalent_level` and `rm_acoustics_equivalent_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `pressures` | BY REFERENCE | COMP-2 table |
| `pressures_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `reference` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### exposure_level

**In plain words:** Tells you the total sound energy of an event. It is shown as the level of a sound that lasts one second. A long event gives a higher number than a short one.

**Inputs:**
- `pressures`: sound pressure samples, in the same unit as `reference` (for example Pa). At least one value. Each value is finite.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `reference`: the reference pressure, in the same unit. Finite and greater than 0.

**Result:** the sound exposure level (SEL) in dB.

**It fails when:** `pressures` is empty or not finite, or `sample_rate` or `reference` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Call:** `rm_acoustics_exposure_level` and `rm_acoustics_exposure_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `pressures` | BY REFERENCE | COMP-2 table |
| `pressures_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `reference` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### exposure_level_from_leq

**In plain words:** Turns a known average level and a duration into the exposure level. Use it when you do not have the pressure samples.

**Inputs:**
- `leq`: the average level in dB. Finite.
- `duration`: the time of the event in seconds. Finite and greater than 0.

**Result:** the sound exposure level in dB.

**It fails when:** `leq` is not finite, or `duration` is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_exposure_level_from_leq` and `rm_acoustics_exposure_level_from_leq_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `leq` | BY VALUE | COMP-2 |
| `duration` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### exceedance_level

**In plain words:** Tells you the level that a sound is louder than for a chosen percent of the time. For example, L10 is the level that is exceeded for 10 percent of the time. It shows the loud peaks of a noise.

**Inputs:**
- `levels`: a list of measured levels in dB. At least one value. Each value is finite. The function sorts this list in place, largest first.
- `percent`: the percent of time, from 0 to 100. Finite. Give 10 for 10 percent, not 0.1.

**Result:** the level in dB.

**It fails when:** `levels` is empty or not finite, or `percent` is not finite or is outside 0 to 100 (invalid input). The list is not changed in that case.

**Call:** `rm_acoustics_exceedance_level` and `rm_acoustics_exceedance_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `percent` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### mass_law_normal

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound hits it straight on. A heavier wall and a higher frequency give a higher number.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Call:** `rm_acoustics_mass_law_normal` and `rm_acoustics_mass_law_normal_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `surface_mass` | BY VALUE | COMP-2 |
| `frequency` | BY VALUE | COMP-2 |
| `impedance` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### mass_law_diffuse

**In plain words:** Tells you how much sound a heavy, thin wall stops when the sound comes from all directions, as in a room.

**Inputs:**
- `surface_mass`: mass of the wall for each square metre, in kg/m^2. Finite and greater than 0.
- `frequency`: frequency in Hz. Finite and greater than 0.
- `impedance`: impedance of the air in rayl. Finite and greater than 0.
- `limit_angle`: the largest angle of the sound to the wall, in radians (not degrees). Finite, greater than 0 and at most pi/2.

**Result:** transmission loss in dB.

**It fails when:** an input is not finite or is 0 or less, or the angle is above pi/2 (invalid input). It also fails when an inner value or the result is not a finite number (no value).

**Call:** `rm_acoustics_mass_law_diffuse` and `rm_acoustics_mass_law_diffuse_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `surface_mass` | BY VALUE | COMP-2 |
| `frequency` | BY VALUE | COMP-2 |
| `impedance` | BY VALUE | COMP-2 |
| `limit_angle` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### critical_frequency

**In plain words:** Tells you the frequency where a plate, such as glass or a board, lets much more sound through. You need it to avoid weak spots in a wall.

**Inputs:**
- `speed`: speed of sound in the air, in m/s. Finite and greater than 0.
- `thickness`: plate thickness in metres (not millimetres). Finite and greater than 0.
- `young_modulus`: stiffness of the material in pascal (Pa). Finite and greater than 0.
- `density`: density of the material in kg/m^3. Finite and greater than 0.
- `poisson_ratio`: how much the material gets thinner when you stretch it. No unit. Finite, from 0 up to but not including 1.

**Result:** the critical frequency in Hz.

**It fails when:** an input is not finite, one of the first four inputs is 0 or less, or the Poisson ratio is outside 0 to 1 (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_critical_frequency` and `rm_acoustics_critical_frequency_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `speed` | BY VALUE | COMP-2 |
| `thickness` | BY VALUE | COMP-2 |
| `young_modulus` | BY VALUE | COMP-2 |
| `density` | BY VALUE | COMP-2 |
| `poisson_ratio` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### absorption_area

**In plain words:** Tells you how much sound all the surfaces of a room take in, as one number. You need it for the Sabine reverberation time.

**Inputs:**
- `areas`: the area of each surface, for example in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. The list has the same length as `areas`. Each value is finite and from 0 to 1. Do not use percent.

**Result:** the absorption area in the same unit as the areas (for example m^2).

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the sum is not finite (no value).

**Call:** `rm_acoustics_absorption_area` and `rm_acoustics_absorption_area_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `areas` | BY REFERENCE | COMP-2 table |
| `areas_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `coefficients` | BY REFERENCE | COMP-2 table |
| `coefficients_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### mean_absorption_coefficient

**In plain words:** Tells you the average absorption of a room, when large surfaces count more than small ones. You need it for the Eyring reverberation time.

**Inputs:**
- `areas`: the area of each surface, in one unit. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.

**Result:** the mean coefficient, from 0 to 1, no unit.

**It fails when:** a list is empty or not finite, an area is negative, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when the total area is 0 or the result is not finite (no value).

**Call:** `rm_acoustics_mean_absorption_coefficient` and `rm_acoustics_mean_absorption_coefficient_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `areas` | BY REFERENCE | COMP-2 table |
| `areas_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `coefficients` | BY REFERENCE | COMP-2 table |
| `coefficients_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### sabine_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume and its absorption area. It works best in rooms with little absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `absorption_area`: absorption area in m^2. Finite and 0 or more.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, or the absorption area or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Call:** `rm_acoustics_sabine_reverberation_time` and `rm_acoustics_sabine_reverberation_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `absorption_area` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `attenuation` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### eyring_reverberation_time

**In plain words:** Tells you how long sound rings in a room, when you know the room volume, the total surface area and the mean absorption. It is better than Sabine for rooms with much absorption.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `surface_area`: total area of all room surfaces in m^2. Finite and greater than 0.
- `mean_coefficient`: mean absorption coefficient. Finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds. A coefficient of 1 gives 0.

**It fails when:** an input is not finite, the volume, the surface area or the speed is 0 or less, the coefficient is outside 0 to 1, or the attenuation is negative (invalid input). It also fails when there is no absorption at all or the result is not finite (no value).

**Call:** `rm_acoustics_eyring_reverberation_time` and `rm_acoustics_eyring_reverberation_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `surface_area` | BY VALUE | COMP-2 |
| `mean_coefficient` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `attenuation` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### millington_reverberation_time

**In plain words:** Tells you how long sound rings in a room, with the absorption of each surface counted on its own. Use it when the surfaces are very different.

**Inputs:**
- `volume`: room volume in m^3. Finite and greater than 0.
- `areas`: the area of each surface in m^2. At least one value. Each value is finite and 0 or more.
- `coefficients`: the absorption coefficient of each surface. Same length as `areas`. Each value is finite and from 0 to 1.
- `speed`: speed of sound in m/s. Finite and greater than 0.
- `attenuation`: how much the air takes in, in 1/m. Finite and 0 or more. Give 0 to ignore the air.

**Result:** reverberation time in seconds.

**It fails when:** an input is not finite, the volume or the speed is 0 or less, an area or the attenuation is negative, a list is empty, the lists have different lengths, or a coefficient is outside 0 to 1 (invalid input). It also fails when there is no absorption, when a surface of area 0 has coefficient 1, or when the result is not finite (no value).

**Call:** `rm_acoustics_millington_reverberation_time` and `rm_acoustics_millington_reverberation_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `areas` | BY REFERENCE | COMP-2 table |
| `areas_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `coefficients` | BY REFERENCE | COMP-2 table |
| `coefficients_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `speed` | BY VALUE | COMP-2 |
| `attenuation` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### clarity

**In plain words:** Tells you how clear a room sounds. It compares the early sound with the late sound. A high number means clear speech or music. Use 0.05 s for speech (C50) and 0.08 s for music (C80).

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds (not milliseconds). Finite and greater than 0.

**Result:** the clarity in dB.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0, or the early or late part has no energy (no value).

**Call:** `rm_acoustics_clarity` and `rm_acoustics_clarity_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `early_time` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### definition

**In plain words:** Tells you what part of the sound energy comes early. A value near 1 means that most energy comes early. Use 0.05 s for D50.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.
- `early_time`: the end of the early part, in seconds. Finite and greater than 0.

**Result:** a fraction from 0 to 1. It is not a percent.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` or `early_time` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Call:** `rm_acoustics_definition` and `rm_acoustics_definition_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `early_time` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### centre_time

**In plain words:** Tells you the average time at which the sound energy arrives. A small time means a clear, direct sound. You do not need to choose an early time.

**Inputs:**
- `impulse`: the impulse response, a list of samples. At least one value. Each value is finite. The first sample is the direct sound.
- `sample_rate`: samples each second, in Hz. Finite and greater than 0.

**Result:** the centre time in seconds.

**It fails when:** `impulse` is empty or not finite, or `sample_rate` is not finite or is 0 or less (invalid input). It also fails when all samples are 0 (no value).

**Call:** `rm_acoustics_centre_time` and `rm_acoustics_centre_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `impulse` | BY REFERENCE | COMP-2 table |
| `impulse_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### a_weighting

**In plain words:** Tells you the correction that makes a level match how a person hears at one frequency. A is the common weighting for noise at work and in the street.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the A correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_a_weighting` and `rm_acoustics_a_weighting_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `frequency` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### c_weighting

**In plain words:** Tells you the correction for the C weighting at one frequency. C changes loud, low sounds less than A does. It is used for peak and bass-heavy noise.

**Inputs:**
- `frequency`: frequency in Hz (not radians for each second). Finite and greater than 0.

**Result:** the C correction in dB. Add it to the level at this frequency. It is about 0 dB at 1000 Hz, not exactly 0.

**It fails when:** the frequency is not finite or is 0 or less (invalid input). It also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_c_weighting` and `rm_acoustics_c_weighting_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `frequency` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### frequency_weighting

**In plain words:** Gives you the A, C or Z correction, and you choose which one when you call it. Use it when the choice comes from your user or your settings.

**Inputs:**
- `weighting`: `A`, `C` or `Z`.
- `frequency`: frequency in Hz. Finite and greater than 0. This is also true for Z.

**Result:** the correction in dB. For Z it is exactly 0.

**It fails when:** the frequency is not finite or is 0 or less, also for Z (invalid input). For A and C it also fails when the result is not a finite number (no value).

**Call:** `rm_acoustics_frequency_weighting` and `rm_acoustics_frequency_weighting_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `frequency` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### highest_band_index

**In plain words:** Tells you the highest band that a sample rate can give, so you know which bands a recording cannot give.

**Inputs:** `fraction`: the band size as a part of an octave (1 is an octave). `sample_rate`: samples per second, in hertz.

**Result:** the highest band number whose upper edge is below half the sample rate. Band 0 is at 1000 Hz.

**It fails when:** `fraction` is 0 or `sample_rate` is not positive and finite (invalid input), or no band fits (no value).

**Call:** `rm_acoustics_highest_band_index` and `rm_acoustics_highest_band_index_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | BINARY-LONG SIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### calibration_factor

**In plain words:** Tells you the factor that turns your samples into pascal, from a recording of a calibrator.

**Inputs:** `samples`: the recording of the calibrator. `known_rms`: its rms pressure in pascal.

**Result:** the factor `c` so that `c` times a sample is in pascal.

**It fails when:** `samples` is empty or not finite, `known_rms` is not positive (invalid input), or all samples are zero (no value).

**Call:** `rm_acoustics_calibration_factor` and `rm_acoustics_calibration_factor_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `known_rms` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### calibration_level_u

**In plain words:** Tells you how many decibels of uncertainty a calibration factor adds to every level.

**Inputs:** `calibration`: the factor. `calibration_u`: its standard uncertainty, 0 or more.

**Result:** the standard uncertainty in dB, `20 / ln 10 * u / c` (first order).

**It fails when:** `calibration` is not positive or `calibration_u` is negative (invalid input).

**Call:** `rm_acoustics_calibration_level_u` and `rm_acoustics_calibration_level_u_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `calibration` | BY VALUE | COMP-2 |
| `calibration_u` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_bank_design

**In plain words:** Designs the band filters of consecutive bands for a sample rate.

**Inputs:** `fraction`, `first_index`: the first band. `order`: 1 to 4 sections for each band. `sample_rate` in hertz. `sos`: room for `bands * order` sections.

**Result:** the number of bands that fit in `sos`.

**It fails when:** `order` is outside 1 to 4, `sos` is too short, or a band is above half the sample rate (invalid input).

**Call:** `rm_acoustics_band_bank_design` and `rm_acoustics_band_bank_design_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `first_index` | BY VALUE | BINARY-LONG SIGNED |
| `order` | BY VALUE | BINARY-LONG UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_bank_accumulate

**In plain words:** Adds the energy of a part of a recording to each band. Call it for each part of a recording that comes in parts.

**Inputs:** `order`, `sos` (from `band_bank_design`), `state` (zero at the start, kept between calls), `samples`, `calibration` and `energy` (zero at the start).

**Result:** nothing. `energy` has the sums of squares in pascal squared. Any split into parts gives the same bits as one call.

**It fails when:** `order`, `sos`, `state` or `energy` have a wrong size, or `samples` is not finite (invalid input). A value that overflows gives no value.

**Call:** `rm_acoustics_band_bank_accumulate` and `rm_acoustics_band_bank_accumulate_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `order` | BY VALUE | BINARY-LONG UNSIGNED |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `calibration` | BY VALUE | COMP-2 |
| `energy` | BY REFERENCE | COMP-2 table |
| `energy_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_bank_levels

**In plain words:** Turns the band energies of a recording into levels in decibels.

**Inputs:** `energy`: from `band_bank_accumulate`. `count`: the number of samples. `reference`: reference pressure in pascal.

**Result:** one level in dB for each band, in `out`.

**It fails when:** `energy` is empty, `count` is 0, `reference` is not positive or `out` is too short (invalid input). A band with no energy gives no value.

**Call:** `rm_acoustics_band_bank_levels` and `rm_acoustics_band_bank_levels_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `energy` | BY REFERENCE | COMP-2 table |
| `energy_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `count` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `reference` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### recording_band_levels

**In plain words:** Tells you the level of each octave or fractional-octave band of a recording, in one call.

**Inputs:** `fraction`, `first_index`, `order` (3 or 4 is usual), `samples`, a `Setup` with `sample_rate`, `calibration` (1 if the samples are in pascal) and `reference` (0.00002 Pa usual), then work memory `sos` and `state` of `bands * order` entries and `out` with one slot for each band.

**Result:** the equivalent level of each band in dB, in `out`.

**It fails when:** an argument is invalid, including a band above half the sample rate (invalid input), or a band has no energy (no value).

**Call:** `rm_acoustics_recording_band_levels` and `rm_acoustics_recording_band_levels_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `first_index` | BY VALUE | BINARY-LONG SIGNED |
| `order` | BY VALUE | BINARY-LONG UNSIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `calibration` | BY VALUE | COMP-2 |
| `reference` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### weighted_energy_accumulate

**In plain words:** Adds the energy of a part of a recording after one filter (a weighting, or none). It is the stream form of the total level.

**Inputs:** `sos`: the weighting sections, or none for Z. `state`, `samples`, `calibration`, and `energy` (zero at the start).

**Result:** nothing. `energy` grows by the sum of squares in pascal squared, in sample order.

**It fails when:** `state` is too short, `samples` is not finite or `calibration` is not positive (invalid input). Overflow gives no value.

**Call:** `rm_acoustics_weighted_energy_accumulate` and `rm_acoustics_weighted_energy_accumulate_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `calibration` | BY VALUE | COMP-2 |
| `energy` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### recording_total_level

**In plain words:** Tells you the total A, C or Z level of a recording, in one call.

**Inputs:** `weighting`, `samples`, a `Setup`, and work memory `sos` and `state` of at least 3 entries.

**Result:** the equivalent level in dB.

**It fails when:** an argument is invalid (invalid input), or the recording has no energy (no value).

**Call:** `rm_acoustics_recording_total_level` and `rm_acoustics_recording_total_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `calibration` | BY VALUE | COMP-2 |
| `reference` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### recording_level_series

**In plain words:** Tells you the level against time of a recording, with A, C or Z weighting and Fast or Slow time weighting.

**Inputs:** `weighting`, `samples`, a `Setup`, `time_constant` (0.125 s Fast, 1 s Slow), work memory `sos` and `state`, and `out` with one slot for each sample.

**Result:** one level in dB for each sample, in `out`. Silence at the start gives negative infinity.

**It fails when:** an argument is invalid (invalid input), or a value overflows (no value).

**Call:** `rm_acoustics_recording_level_series` and `rm_acoustics_recording_level_series_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `calibration` | BY VALUE | COMP-2 |
| `reference` | BY VALUE | COMP-2 |
| `time_constant` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### programme_loudness

**In plain words:** Tells you the gated integrated loudness of a programme in LKFS, from its channels and the sample rate.

**Inputs:** `channels`: one slice of samples for each channel, in the order of the layout. `layout`: `Layout::Mono`, `Stereo` or `Surround51`. `sample_rate`: samples per second. `segments`: your work memory, at least one value for each 100 ms of the programme.

**Result:** the loudness in LKFS.

**It fails when:** the number of channels differs from the layout, an input is invalid (invalid input), or the programme is silent, shorter than 400 ms or below the gate (no value).

**Call:** `rm_acoustics_programme_loudness` and `rm_acoustics_programme_loudness_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `layout` | BY VALUE | BINARY-LONG SIGNED |
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `frames` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `segments` | BY REFERENCE | COMP-2 table |
| `segments_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### channel_weights

**In plain words:** Tells you the weight of each channel of a layout: 1 for left, right and centre, 1.41 for the surround channels and 0 for the low-frequency channel.

**Inputs:** `layout` and `weights`, the memory that gets the weights (6 values are enough).

**Result:** the number of channels, and the weights in `weights`.

**It fails when:** `weights` is too short (invalid input).

**Call:** `rm_acoustics_channel_weights` and `rm_acoustics_channel_weights_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `layout` | BY VALUE | BINARY-LONG SIGNED |
| `weights` | BY REFERENCE | COMP-2 table |
| `weights_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### k_weighting_design

**In plain words:** Tells you the two filter sections of the K-weighting (a high shelf and a high-pass) for a sample rate.

**Inputs:** `sample_rate`: samples per second. At 48000 Hz the sections are the values of the standard. At another rate the response is the same as at 48 kHz: the poles are exact and the numerator is a three-point fit (our choice). The largest error is 0.025 dB at 8000 Hz and 0.24 dB at 4000 Hz. Below 4000 Hz the filter is less exact. Below about 100 Hz it is not usable, because the high-pass is near half the rate.

**Result:** two sections `[b0, b1, b2, 1, a1, a2]`.

**It fails when:** `sample_rate` is not positive and finite (invalid input).

**Call:** `rm_acoustics_k_weighting_design` and `rm_acoustics_k_weighting_design_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `sample_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### segment_length

**In plain words:** Tells you how many samples are in a segment of 100 ms.

**Inputs:** `sample_rate`: samples per second, 5 Hz to 2e9 Hz.

**Result:** the number of samples (the rate times 0.1, rounded).

**It fails when:** `sample_rate` is outside the range (invalid input).

**Call:** `rm_acoustics_segment_length` and `rm_acoustics_segment_length_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `sample_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### segment_powers

**In plain words:** Tells you the weighted mean power of each 100 ms segment of the filtered channels.

**Inputs:** `channels`, `weights` (one for each channel), `sample_rate`, `state` (the filter memory, start with zeros) and `out`, one slot for each segment.

**Result:** the number of segments, and their powers in `out`.

**It fails when:** an input is invalid (invalid input), or there is less than one segment (no value).

**Call:** `rm_acoustics_segment_powers` and `rm_acoustics_segment_powers_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `samples` | BY REFERENCE | COMP-2 table |
| `samples_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `frames` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `channel_count` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `weights` | BY REFERENCE | COMP-2 table |
| `weights_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `written` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### loudness_from_power

**In plain words:** Turns a mean power into a loudness in LKFS: `-0.691 + 10 log10(power)`.

**Inputs:** `power`: the weighted sum of the mean squares of the filtered channels.

**Result:** the loudness in LKFS.

**It fails when:** `power` is negative or not finite (invalid input), or 0 (no value).

**Call:** `rm_acoustics_loudness_from_power` and `rm_acoustics_loudness_from_power_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `power` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### loudness_from_power_u

**In plain words:** Tells you the standard uncertainty in LKFS of a loudness, from the uncertainty of its power.

**Inputs:** `power` and `power_u`, its standard uncertainty (first order).

**Result:** the uncertainty in LKFS.

**It fails when:** `power` is not positive or `power_u` is negative (invalid input).

**Call:** `rm_acoustics_loudness_from_power_u` and `rm_acoustics_loudness_from_power_u_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `power` | BY VALUE | COMP-2 |
| `power_u` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### windowed_loudness

**In plain words:** Tells you the loudness of each window of successive segments.

**Inputs:** `segments`, `window` (the number of segments) and `out`.

**Result:** the number of values, and the loudness of each window in `out` (negative infinity for silence).

**It fails when:** `window` is 0, a segment is negative, or `out` is too short (invalid input); fewer segments than the window (no value).

**Call:** `rm_acoustics_windowed_loudness` and `rm_acoustics_windowed_loudness_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `segments` | BY REFERENCE | COMP-2 table |
| `segments_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `window` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `written` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### momentary_loudness_series

**In plain words:** Tells you the momentary loudness (the last 400 ms) at each segment.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Call:** `rm_acoustics_momentary_loudness_series` and `rm_acoustics_momentary_loudness_series_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `segments` | BY REFERENCE | COMP-2 table |
| `segments_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `written` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### short_term_loudness_series

**In plain words:** Tells you the short-term loudness (the last 3 s) at each segment.

**Inputs:** `segments` from `segment_powers` and `out`.

**Result:** the number of values, and the loudness in `out`.

**It fails when:** as `windowed_loudness`.

**Call:** `rm_acoustics_short_term_loudness_series` and `rm_acoustics_short_term_loudness_series_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `segments` | BY REFERENCE | COMP-2 table |
| `segments_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `written` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### integrated_loudness

**In plain words:** Tells you the gated loudness of a programme from its segment powers: blocks at or below -70 LKFS and blocks 10 LU below the rest are left out.

**Inputs:** `segments`: the powers from `segment_powers`.

**Result:** the loudness in LKFS.

**It fails when:** a segment is negative or not finite (invalid input); fewer than 4 segments or no block above the gate (no value).

**Call:** `rm_acoustics_integrated_loudness` and `rm_acoustics_integrated_loudness_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `segments` | BY REFERENCE | COMP-2 table |
| `segments_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### band_filter

**In plain words:** Designs a band-pass filter for one octave or fractional-octave band, as second-order sections. Use it to cut one band out of a sampled signal.

**Inputs:** `fraction`, `index` (the band, as for `band_edges`), `order` (1 to 4), `sample_rate` in Hz, and `sos`: work memory of `order` rows of 6 numbers.

**Result:** the number of rows written, in `out`. Each row is `b0, b1, b2, 1, a1, a2`. Pass the rows to `sos_response_db` and `sos_filter`.

**It fails when:** `fraction` is 0, `order` is not 1 to 4, `sample_rate` is not finite and positive or is at most twice the upper band edge, or `sos` is too short (invalid input). A band edge or a coefficient that is not finite gives no value.

**Call:** `rm_acoustics_band_filter` and `rm_acoustics_band_filter_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `index` | BY VALUE | BINARY-LONG SIGNED |
| `order` | BY VALUE | BINARY-LONG UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### exponential_mean_squares

**In plain words:** Writes the time-weighted mean square of a pressure signal, as a sound level meter with Fast or Slow response does. Use it to follow how the level changes with time.

**Inputs:** `pressures`: the signal in pascal. `sample_rate` in Hz. `time_constant` in seconds (0.125 for Fast, 1 for Slow). `out`: one slot for each sample.

**Result:** the mean square of each sample, in `out`, in Pa squared.

**It fails when:** `pressures` is empty or not finite, `sample_rate` or `time_constant` is not finite and positive, or `out` is shorter than `pressures` (invalid input). A mean square that is not finite gives no value.

**Call:** `rm_acoustics_exponential_mean_squares` and `rm_acoustics_exponential_mean_squares_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `pressures` | BY REFERENCE | COMP-2 table |
| `pressures_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `time_constant` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### max_time_weighted_level

**In plain words:** Tells you the largest time-weighted level of a pressure signal (Lmax), in dB. Use it for the loudest moment with Fast or Slow response.

**Inputs:** `pressures`, `sample_rate` and `time_constant` as for `exponential_mean_squares`, and `reference`: the reference pressure, usually 0.00002 Pa.

**Result:** the largest time-weighted level in dB.

**It fails when:** an argument is invalid, or `reference` is not finite and positive (invalid input). A largest mean square of zero, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_max_time_weighted_level` and `rm_acoustics_max_time_weighted_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `pressures` | BY REFERENCE | COMP-2 table |
| `pressures_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `time_constant` | BY VALUE | COMP-2 |
| `reference` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### daily_exposure_level

**In plain words:** Tells you the exposure level of a day from the levels and the durations of its parts, scaled to a reference duration. Use it for a work shift with different noise periods.

**Inputs:** `levels`: the level of each part in dB. `durations`: the length of each part, 0 or more, in one time unit. `reference_duration`: more than 0, in the same unit.

**Result:** the daily exposure level in dB.

**It fails when:** a level is not finite, a duration is negative, the tables are empty or have different lengths, or `reference_duration` is not positive (invalid input). No exposure, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_daily_exposure_level` and `rm_acoustics_daily_exposure_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `durations` | BY REFERENCE | COMP-2 table |
| `durations_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `reference_duration` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### noise_dose

**In plain words:** Tells you the noise dose in percent from the levels and the durations of the parts of a day. Use it to compare an exposure with a criterion.

**Inputs:** `levels` and `durations` as for `daily_exposure_level`, `criterion_level` in dB, `criterion_duration` (more than 0), `exchange_rate` in dB (more than 0), `threshold` in dB. Parts below the threshold do not count.

**Result:** the dose in percent. 100 is the criterion.

**It fails when:** an argument is invalid (invalid input). No part at or above the threshold, a dose of zero, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_noise_dose` and `rm_acoustics_noise_dose_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `durations` | BY REFERENCE | COMP-2 table |
| `durations_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `criterion_level` | BY VALUE | COMP-2 |
| `criterion_duration` | BY VALUE | COMP-2 |
| `exchange_rate` | BY VALUE | COMP-2 |
| `threshold` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### rectangular_mode_frequency

**In plain words:** Tells you the frequency of one standing-wave mode of a box-shaped room, in Hz. Use it to find the low-frequency problems of a room.

**Inputs:** `lengths`: the three sides in metres. `orders`: the mode numbers for the three sides, 0 or more. `speed`: speed of sound in m/s.

**Result:** the mode frequency in Hz.

**It fails when:** a length or the speed is not positive and finite (invalid input). All orders 0, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_rectangular_mode_frequency` and `rm_acoustics_rectangular_mode_frequency_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `lengths` | BY REFERENCE | COMP-2 table |
| `lengths_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `orders` | BY REFERENCE | BINARY-LONG UNSIGNED table |
| `orders_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `speed` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### fitzroy_reverberation_time

**In plain words:** Tells you how long sound rings in a box-shaped room where the pairs of opposite walls differ in absorption. Use it when the three directions of the room differ.

**Inputs:** `volume` in cubic metres. `areas`: the area of each pair of walls in square metres. `coefficients`: the absorption coefficient of each pair, more than 0 and at most 1. `speed` in m/s.

**Result:** the reverberation time in seconds.

**It fails when:** an argument is invalid (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_fitzroy_reverberation_time` and `rm_acoustics_fitzroy_reverberation_time_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `areas` | BY REFERENCE | COMP-2 table |
| `areas_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `coefficients` | BY REFERENCE | COMP-2 table |
| `coefficients_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `speed` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### weighting_filter

**In plain words:** Designs a digital A or C weighting filter as second-order sections. Use it to weight a sampled signal in the time domain.

**Inputs:** `weighting`: A, C or Z as in `frequency_weighting`. `sample_rate` in Hz, more than 2000 for A and C. `sos`: work memory of 3 rows (A) or 2 rows (C) of 6 numbers.

**Result:** the number of rows written, in `out`. Z writes no row.

**It fails when:** `sample_rate` is not valid or `sos` is too short (invalid input). A design that cannot be shown gives no value.

**Call:** `rm_acoustics_weighting_filter` and `rm_acoustics_weighting_filter_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `sample_rate` | BY VALUE | COMP-2 |
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### sos_response_db

**In plain words:** Tells you the magnitude response in dB of a filter that is given as second-order sections, at one frequency. Use it to check a filter design.

**Inputs:** `sos`: the rows of the filter. `frequency` and `sample_rate` in Hz.

**Result:** the response in dB. A filter with no rows gives 0 dB.

**It fails when:** `sos` is not valid, `frequency` or `sample_rate` is not finite and positive, or the frequency is at or above half the sample rate (invalid input). A response of zero, or one that is not finite, gives no value.

**Call:** `rm_acoustics_sos_response_db` and `rm_acoustics_sos_response_db_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `frequency` | BY VALUE | COMP-2 |
| `sample_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### sos_filter

**In plain words:** Filters a block of samples with second-order sections and keeps the filter state between calls. Use it to process a signal in blocks.

**Inputs:** `sos`: the rows of the filter. `state`: 2 numbers for each row, 0 at the start. `input`: the samples. `out`: one slot for each sample.

**Result:** the filtered samples, in `out`. The new state is in `state`: pass it to the next call.

**It fails when:** `sos` is not valid, `state` is short or not finite, `input` is not finite, or `out` is short (invalid input). An overflow gives no value.

**Call:** `rm_acoustics_sos_filter` and `rm_acoustics_sos_filter_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `sos` | BY REFERENCE | COMP-2 table |
| `sos_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `state` | BY REFERENCE | COMP-2 table |
| `state_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `input` | BY REFERENCE | COMP-2 table |
| `input_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### weighted_band_levels

**In plain words:** Adds the A, C or Z correction to each band level of an octave or fractional-octave spectrum. Use it to weight a spectrum.

**Inputs:** `weighting`, `fraction`, `first_index` (the number of the first band) and `band_levels` in dB, in rising band order. `out`: one slot for each band.

**Result:** the weighted level of each band in dB, in `out`.

**It fails when:** `fraction` is 0, `band_levels` is not valid, or `out` is short (invalid input). A centre frequency or a result that cannot be shown gives no value.

**Call:** `rm_acoustics_weighted_band_levels` and `rm_acoustics_weighted_band_levels_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `first_index` | BY VALUE | BINARY-LONG SIGNED |
| `band_levels` | BY REFERENCE | COMP-2 table |
| `band_levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 table |
| `out_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### weighted_total_level

**In plain words:** Tells you the total level in dB of a weighted octave or fractional-octave spectrum. Use it to get one number from a spectrum.

**Inputs:** `weighting`, `fraction`, `first_index` and `band_levels` as for `weighted_band_levels`.

**Result:** the weighted total level in dB.

**It fails when:** `fraction` is 0 or `band_levels` is not valid (invalid input). A centre frequency or a result that cannot be shown gives no value.

**Call:** `rm_acoustics_weighted_total_level` and `rm_acoustics_weighted_total_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `weighting` | BY VALUE | BINARY-LONG SIGNED |
| `fraction` | BY VALUE | BINARY-LONG UNSIGNED |
| `first_index` | BY VALUE | BINARY-LONG SIGNED |
| `band_levels` | BY REFERENCE | COMP-2 table |
| `band_levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### allowed_duration

**In plain words:** Tells you how long a person may stay at a level before the dose reaches 100 percent. Use it to see how fast the allowed time falls as the level rises.

**Inputs:** `level` in dB. `criterion_level` in dB. `criterion_duration`: more than 0, the allowed time at the criterion level. `exchange_rate`: more than 0, in dB for each halving of the time.

**Result:** the allowed duration, in the unit of `criterion_duration`.

**It fails when:** `level` is not finite, or `criterion_duration` or `exchange_rate` is not finite and positive (invalid input). A result of zero, or one that is not finite, gives no value.

**Call:** `rm_acoustics_allowed_duration` and `rm_acoustics_allowed_duration_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `level` | BY VALUE | COMP-2 |
| `criterion_level` | BY VALUE | COMP-2 |
| `criterion_duration` | BY VALUE | COMP-2 |
| `exchange_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### critical_distance

**In plain words:** Tells you the distance from a source at which the direct sound and the reverberant sound have the same level, in metres. Use it to know where a room starts to dominate.

**Inputs:** `directivity`: the factor `Q` of the source, more than 0. `room_constant`: `R` in square metres, more than 0.

**Result:** the critical distance in metres.

**It fails when:** an input is not finite or not positive (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_critical_distance` and `rm_acoustics_critical_distance_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `directivity` | BY VALUE | COMP-2 |
| `room_constant` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### direct_reverberant_level

**In plain words:** Tells you the sound level in dB at a distance from a source in a room, with the direct sound and the reverberant sound added. Use it to predict the level in a room.

**Inputs:** `power_level`: the sound power level of the source in dB. `directivity`: `Q`, more than 0. `distance` in metres, more than 0. `room_constant`: `R` in square metres, more than 0.

**Result:** the level in dB.

**It fails when:** an input is not finite or not positive, also `power_level` (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_direct_reverberant_level` and `rm_acoustics_direct_reverberant_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `power_level` | BY VALUE | COMP-2 |
| `directivity` | BY VALUE | COMP-2 |
| `distance` | BY VALUE | COMP-2 |
| `room_constant` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### dose_to_twa

**In plain words:** Turns a noise dose in percent into a time-weighted average level in dB. Use it to report a dose as a level.

**Inputs:** `dose` in percent, more than 0. `criterion_level` in dB. `exchange_rate`: more than 0, in dB for each halving of the time.

**Result:** the time-weighted average level in dB.

**It fails when:** an input is not valid (invalid input). A dose of zero, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_dose_to_twa` and `rm_acoustics_dose_to_twa_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `dose` | BY VALUE | COMP-2 |
| `criterion_level` | BY VALUE | COMP-2 |
| `exchange_rate` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### eyring_mean_coefficient

**In plain words:** Tells you the mean absorption coefficient of a room that gives a wanted reverberation time by the Eyring rule. Use it to find how absorbent the walls must be.

**Inputs:** `volume` in cubic metres. `surface_area` in square metres. `reverberation_time` in seconds. `speed` of sound in m/s. `attenuation`: the air absorption in 1/m, 0 or more (0 leaves it out).

**Result:** the mean absorption coefficient.

**It fails when:** `volume`, `surface_area`, `reverberation_time` or `speed` is not positive and finite, or `attenuation` is negative or not finite (invalid input). Air absorption alone is more than the wanted decay, or the result is not finite (no value).

**Call:** `rm_acoustics_eyring_mean_coefficient` and `rm_acoustics_eyring_mean_coefficient_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `surface_area` | BY VALUE | COMP-2 |
| `reverberation_time` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `attenuation` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### heat_capacity_ratio_humid_air

**In plain words:** Tells you the heat capacity ratio of humid air from its water vapour fraction. Use it for the speed of sound of humid air.

**Inputs:** `vapour_fraction`: the mole fraction of water vapour, from 0 to 1.

**Result:** the heat capacity ratio (no unit).

**It fails when:** `vapour_fraction` is not finite or is outside 0 to 1 (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_heat_capacity_ratio_humid_air` and `rm_acoustics_heat_capacity_ratio_humid_air_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `vapour_fraction` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### humid_air_density

**In plain words:** Tells you the density of humid air in kg/m3 from the temperature, the pressure and the water vapour fraction.

**Inputs:** `temperature` in kelvin. `pressure` in pascal. `vapour_fraction`: the mole fraction of water vapour, from 0 to 1.

**Result:** the density in kg/m3.

**It fails when:** the temperature, the pressure or the vapour fraction is not valid (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_humid_air_density` and `rm_acoustics_humid_air_density_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `temperature` | BY VALUE | COMP-2 |
| `pressure` | BY VALUE | COMP-2 |
| `vapour_fraction` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### mean_free_path

**In plain words:** Tells you the average distance that a sound ray travels between two wall reflections, in metres. Use it for a rough picture of a room.

**Inputs:** `volume` in cubic metres. `area`: the total wall area in square metres. Both more than 0.

**Result:** the mean free path in metres, `4 V / S`.

**It fails when:** `volume` or `area` is not positive and finite (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_mean_free_path` and `rm_acoustics_mean_free_path_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `area` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### modal_density

**In plain words:** Tells you the estimated number of room modes for each hertz at a frequency. Use it to see how close the modes lie.

**Inputs:** `volume` in cubic metres. `area`: the surface area in square metres. `edge_length`: the total edge length in metres. `frequency` in Hz. `speed` of sound in m/s.

**Result:** the number of modes for each hertz (Weyl estimate).

**It fails when:** an input is not valid (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_modal_density` and `rm_acoustics_modal_density_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `area` | BY VALUE | COMP-2 |
| `edge_length` | BY VALUE | COMP-2 |
| `frequency` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### mode_count

**In plain words:** Tells you the estimated number of room modes up to a frequency. Use it to see how crowded the spectrum of a room is.

**Inputs:** `volume` in cubic metres. `area`: the surface area in square metres. `edge_length`: the total edge length in metres. `frequency` in Hz. `speed` of sound in m/s.

**Result:** the number of modes up to `frequency` (Weyl estimate).

**It fails when:** an input is not valid (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_mode_count` and `rm_acoustics_mode_count_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `area` | BY VALUE | COMP-2 |
| `edge_length` | BY VALUE | COMP-2 |
| `frequency` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### molar_mass_humid_air

**In plain words:** Tells you the molar mass of humid air in kg/mol from its water vapour fraction.

**Inputs:** `vapour_fraction`: the mole fraction of water vapour, from 0 to 1.

**Result:** the molar mass in kg/mol.

**It fails when:** `vapour_fraction` is not finite or is outside 0 to 1 (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_molar_mass_humid_air` and `rm_acoustics_molar_mass_humid_air_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `vapour_fraction` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### peak_level

**In plain words:** Tells you the peak level of a pressure signal in dB, from its largest absolute pressure. Use it for short loud sounds.

**Inputs:** `pressures`: the signal in pascal. `reference`: the reference pressure, usually 0.00002 Pa.

**Result:** the peak level in dB.

**It fails when:** `pressures` is empty or not finite, or `reference` is not finite and positive (invalid input). All pressures 0, or a result that is not finite, gives no value.

**Call:** `rm_acoustics_peak_level` and `rm_acoustics_peak_level_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `pressures` | BY REFERENCE | COMP-2 table |
| `pressures_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `reference` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### room_constant

**In plain words:** Tells you the room constant `R` in square metres from the absorption area and the mean absorption coefficient. Use it for the critical distance and for the direct plus reverberant level.

**Inputs:** `absorption_area` in square metres, more than 0. `mean_coefficient`: from 0 up to but not including 1.

**Result:** the room constant in square metres.

**It fails when:** `absorption_area` is not positive and finite, or `mean_coefficient` is outside 0 to 1 (invalid input). An overflow gives no value.

**Call:** `rm_acoustics_room_constant` and `rm_acoustics_room_constant_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `absorption_area` | BY VALUE | COMP-2 |
| `mean_coefficient` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### sabine_absorption_area

**In plain words:** Tells you the absorption area in square metres that a room needs for a wanted reverberation time by the Sabine rule.

**Inputs:** `volume` in cubic metres. `reverberation_time` in seconds. `speed` of sound in m/s. `attenuation`: the air absorption in 1/m, 0 or more (0 leaves it out).

**Result:** the absorption area in square metres.

**It fails when:** `volume`, `reverberation_time` or `speed` is not positive and finite, or `attenuation` is negative or not finite (invalid input). Air absorption alone is more than the wanted decay, or the result is not finite (no value).

**Call:** `rm_acoustics_sabine_absorption_area` and `rm_acoustics_sabine_absorption_area_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `volume` | BY VALUE | COMP-2 |
| `reverberation_time` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `attenuation` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### schroeder_frequency

**In plain words:** Tells you the Schroeder frequency of a room in Hz. Above it the modes of the room overlap and the sound field is diffuse.

**Inputs:** `reverberation_time` in seconds. `volume` in cubic metres. `speed` of sound in m/s. All more than 0.

**Result:** the Schroeder frequency in Hz.

**It fails when:** an input is not finite or not positive (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_schroeder_frequency` and `rm_acoustics_schroeder_frequency_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `reverberation_time` | BY VALUE | COMP-2 |
| `volume` | BY VALUE | COMP-2 |
| `speed` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### speed_of_sound_humid_air

**In plain words:** Tells you the speed of sound in humid air in m/s from the temperature and the water vapour fraction.

**Inputs:** `temperature` in kelvin. `vapour_fraction`: the mole fraction of water vapour, from 0 to 1.

**Result:** the speed of sound in m/s.

**It fails when:** the temperature or the vapour fraction is not valid (invalid input). A result that is not finite gives no value.

**Call:** `rm_acoustics_speed_of_sound_humid_air` and `rm_acoustics_speed_of_sound_humid_air_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `temperature` | BY VALUE | COMP-2 |
| `vapour_fraction` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | COMP-2 |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

### level_sum_and_distance

**In plain words:** Tells you how loud several machines are together, at a place farther away or closer than where you measured them. One call gives the whole answer in one record.

**Inputs:** `levels`: the level of each source in dB (at least one). `reference_distance`: the distance of the levels, in m. `distance`: the distance that you want, in m. A measured level is a plain number here: the standard deviation of one level goes to the sum with the weight 10^(L_i/10) / sum of 10^(L_j/10).

**Result:** a record of `level_sum`, `attenuation`, `level`, `loudest` (index from 0) and `above_loudest`. The record has 5 fields, 40 bytes with COMP-2 (32 bytes with COMP-1).

**It fails when:** an input is invalid (invalid input), for example NaN, a distance of 0 or a null list.

**Call:** `rm_acoustics_level_sum_and_distance` and `rm_acoustics_level_sum_and_distance_f32`. The `_f32` form uses COMP-1 in place of COMP-2.

| C argument | Pass it | COBOL type |
|---|---|---|
| `levels` | BY REFERENCE | COMP-2 table |
| `levels_len` | BY VALUE | BINARY-DOUBLE UNSIGNED |
| `reference_distance` | BY VALUE | COMP-2 |
| `distance` | BY VALUE | COMP-2 |
| `out` | BY REFERENCE | the record, as a COMP-2 and size_t group |
| `detail` | BY REFERENCE | RM-ACOUSTICS-ERROR-DETAIL |

## Release notes

### 0.1.1

First COBOL copybooks and example.

Source folder: [cobol](https://github.com/ricemath/ricemath-acoustics/tree/main/cobol)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-acoustics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
