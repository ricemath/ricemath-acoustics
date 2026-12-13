# Math::RiceMath::Acoustics, for Perl

@@LANGUAGES@@

@@INTRO@@

This page is for the Perl module `Math::RiceMath::Acoustics`. It has 63 functions, and each has a `_f32` twin. The module calls the Rust core through a C library.

## Install

The module is in no package registry (it is not on CPAN). Build it from a checkout of the repository.

- **Perl:** version 5.20 or later.
- **Platforms:** Linux and macOS. The shared library is a `.so` file on Linux and a `.dylib` file on macOS.
- **Perl modules:** `FFI::Platypus` 2.00 or later. The tests also use `Test2::V0`. Install them with your Perl package manager.
- **Rust:** a Rust toolchain, to build the C library.

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-acoustics-capi
perl -I perl/lib perl/examples/example.pl
```

The loader looks for `target/release/libricemath_acoustics_capi.so` (`.dylib` on macOS). To use another shared library, set `RICEMATH_ACOUSTICS_LIB` to its absolute path **before** you load the module:

```sh
RICEMATH_ACOUSTICS_LIB=/absolute/path/libricemath_acoustics_capi.so perl -I perl/lib perl/examples/example.pl
```

To install the Perl files, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. This does not install the C library. An installed module needs `RICEMATH_ACOUSTICS_LIB` to point to a shared library that you built.

The module exports no names by default. Import the names that you use. This is the import line:

```sh
perl -I perl/lib -e 'use Math::RiceMath::Acoustics qw(db_sum); print db_sum([60, 60]), "\n"'
```

## Quick start

This program gets five results and then shows an error. It is `perl/examples/example.pl`. Run it from the repository root with `perl -I perl/lib perl/examples/example.pl`. A test runs it and compares its output with the block after it.

@@EXBLOCK@@

The last call fails. The program catches the error with `eval` and reads the fields of the error object. The Errors section explains them.

## Functions

@@CONV@@

@@TABLE@@

@@AFTER@@

Each name that is a link has its own section below. The other functions follow the same rules. Their arguments are in the table.

### Words to know

@@WORDS@@

@@PARTS@@
## Errors

@@ERRSOLD@@

To catch an error, use `eval`. Save `$@` at once, because other code can change it:

```perl
my $error;
{
    local $@ = q{};
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
}
if ( ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput') ) {
    printf "%s: bad input %s\n", $error->kind_name, $error->field;
}
```

The error classes are:

- `Math::RiceMath::Acoustics::Error::InvalidInput`: an input is outside its limits.
- `Math::RiceMath::Acoustics::Error::NoValue`: the inputs are valid but no result exists.
- `Math::RiceMath::Acoustics::Error::NullPointer`, `Panic` and `UnknownError`: faults inside the library. You should not see them.

## Number types

- Every function takes Perl numbers and returns a Perl number (a double-precision float).
- Each function has a `_f32` twin. It rounds the inputs and the result to single precision (32 bits). Use it to match single-precision data. The name without the suffix is the normal choice.
- Integer arguments (`fraction`, `index`, `order`, `weighting`, `range`) are Perl integers.
- A list argument is an array reference of numbers, for example `[ 60, 60 ]`.

## Accuracy

The test data compares each function with a reference value that is worked out with 60 decimal digits. It covers 35 functions with 1,072 double-precision rows and 1,063 single-precision rows. The Perl tests replay these rows through the Perl module and compare the result bits with the Rust core.

The largest error is for `band_edges`. It is 14.563 for double precision and 33.236 for single precision. The unit is `eps × scale`, where `eps` is the rounding step of the number type. The allowed limit for these rows is 64 for double precision and 256 for single precision. The [validation report](@@B@@docs/validation-report.json) lists every function.

These checks describe the test data. They do not promise the same accuracy for every input.

## Release notes

Only changes that a user of the Perl module can see are listed. The full list is in [CHANGELOG.md](@@B@@CHANGELOG.md).

- **Unreleased (module version 0.1.1):** the Perl module `Math::RiceMath::Acoustics` calls the C library. It has 63 functions in double precision and 63 `_f32` twins. It is in no package registry. Build it from a checkout, as the Install section shows.
- The Rust crate `ricemath-acoustics` has the same functions. Its releases are 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07) on crates.io. The Perl module has no release of its own yet.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-acoustics/issues).

## Technical notes

This part is for people who maintain the binding.

@@WHY@@

### Setup details

@@SETUPOLD@@

@@LINT@@

@@FOOTER@@
