//! Routes O/X replay and P properties for daily exposure and noise dose.
#[cfg(test)]
mod common;
use ricemath_acoustics::levels::{allowed_duration, daily_exposure_level, dose_to_twa, noise_dose};
use ricemath_acoustics::{Error, Float};

fn properties<T: Float>() {
    let t = T::from_f64;
    let (lc, tc) = (t(85.0), t(8.0));
    for q in [t(3.0), t(4.0), t(5.0)] {
        let dose = noise_dose(&[lc], &[tc], lc, tc, q, lc).unwrap();
        assert!(common::close(dose, t(100.0), 32.0));
        assert!(common::close(dose_to_twa(dose, lc, q).unwrap(), lc, 32.0));
        let full = allowed_duration(lc, lc, tc, q).unwrap();
        let half = allowed_duration(lc + q, lc, tc, q).unwrap();
        assert!(common::close(full, T::TWO * half, 32.0));
    }
    let (levels, durations) = ([t(70.0), t(85.0), t(94.0)], [t(2.0), t(3.0), t(0.5)]);
    let q = T::TEN * T::TWO.log10();
    let dose = noise_dose(&levels, &durations, lc, tc, q, t(0.0)).unwrap();
    let lex = daily_exposure_level(&levels, &durations, tc).unwrap();
    assert!(common::close(dose_to_twa(dose, lc, q).unwrap(), lex, 128.0));
    // A zero-duration extreme must not suppress the only positive contribution.
    let extreme = if T::MANTISSA_DIGITS == 24 {
        t(380.0)
    } else {
        t(3500.0)
    };
    assert!(common::close(
        daily_exposure_level(&[extreme, lc], &[T::ZERO, tc], tc).unwrap(),
        lc,
        32.0
    ));
    assert!(matches!(
        noise_dose(&[lc], &[tc], lc, tc, q, lc + T::ONE),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn occupational_properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    let mut counts = [(0, 0, 0); 4];
    let mut failures = Vec::new();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tvariant\targs\terror\to\tscale\tk\tx")
    );
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<_> = f[2].split(';').collect();
        let number = |s: &str| T::from_f64(common::num(s));
        let slice = |s: &str| -> Vec<T> {
            if s == "_" {
                Vec::new()
            } else {
                s.split(',').map(number).collect()
            }
        };
        let (which, got) = match f[0] {
            "daily_exposure_level" => (
                0,
                daily_exposure_level(&slice(a[0]), &slice(a[1]), number(a[2])),
            ),
            "noise_dose" => (
                1,
                noise_dose(
                    &slice(a[0]),
                    &slice(a[1]),
                    number(a[2]),
                    number(a[3]),
                    number(a[4]),
                    number(a[5]),
                ),
            ),
            "allowed_duration" => (
                2,
                allowed_duration(number(a[0]), number(a[1]), number(a[2]), number(a[3])),
            ),
            "dose_to_twa" => (3, dose_to_twa(number(a[0]), number(a[1]), number(a[2]))),
            other => panic!("unknown function {other}"),
        };
        counts[which].0 += 1;
        if f[3] != "-" {
            counts[which].1 += 1;
            let ok = match f[3].strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{line}: got {got:?}"));
            }
            continue;
        }
        {
            let (o, scale, k) = (common::num(f[4]), common::num(f[5]), common::num(f[6]));
            let bound = k * common::eps::<T>() * scale;
            match got.map(Float::to_f64) {
                Ok(y) => {
                    if !common::within((y - o).abs(), bound) {
                        failures.push(format!("route O: {line}: got {y:e}, bound {bound:e}"));
                    }
                    if f[7] != "-" {
                        counts[which].2 += 1;
                        let x = common::num(f[7]);
                        if !common::within((y - x).abs(), bound + 1e-6 * scale) {
                            failures.push(format!("route X: {line}: got {y:e}"));
                        }
                    }
                }
                Err(e) => failures.push(format!("{line}: got {e:?}")),
            }
        }
    }
    common::finish("noise_dose", &failures);
    for (rows, errors, x) in counts {
        assert!(rows >= 40 && errors >= 10 && x >= 35);
    }
}

#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/noise_dose.tsv"));
    replay::<f32>(include_str!("data/noise_dose_f32.tsv"));
}
