# Methods of the functions of `uncertain`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## Measured::new

Makes a measured number: a value and its standard deviation (same unit as the value).

Steps: when std_dev is finite and >= 0, stores both; else returns UncertainError::BadStdDev. The value is not checked here; the function that receives it checks its range.

Range and errors: std_dev finite and >= 0.

Source: a constructor; the definition is this section.

## Measured::exact

Makes a measured number with standard deviation 0.

Steps: stores the value and T::ZERO. Cannot fail.

Source: a constructor; no source.

## Measured::value

The stored value.

Steps: returns the field. Cannot fail.

Source: an accessor; no source.

## Measured::std_dev

The stored standard deviation, always finite and >= 0.

Steps: returns the field. Cannot fail.

Source: an accessor; no source.
