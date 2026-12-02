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
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<Vec<T>> = f[2]
            .split(';')
            .map(|s| {
                s.split(',')
                    .filter(|v| *v != "_")
                    .map(|v| T::from_f64(common::num(v)))
                    .collect()
            })
            .collect();
        let scalar = |i: usize| a[i][0];
        let (which, got) = match f[0] {
            "daily_exposure_level" => (0, daily_exposure_level(&a[0], &a[1], scalar(2))),
            "noise_dose" => (
                1,
                noise_dose(&a[0], &a[1], scalar(2), scalar(3), scalar(4), scalar(5)),
            ),
            "allowed_duration" => (
                2,
                allowed_duration(scalar(0), scalar(1), scalar(2), scalar(3)),
            ),
            "dose_to_twa" => (3, dose_to_twa(scalar(0), scalar(1), scalar(2))),
            other => panic!("unknown function {other}"),
        };
        counts[which].0 += 1;
        if f[3] != "-" {
            counts[which].1 += 1;
            let ok = match f[3].strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(ok, "{line}: got {got:?}");
        } else {
            let (o, scale, k) = (common::num(f[4]), common::num(f[5]), common::num(f[6]));
            let bound = k * common::eps::<T>() * scale;
            let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
            assert!(
                common::within((y - o).abs(), bound),
                "route O: {line}: got {y:e}"
            );
            if let Some(x) = common::opt(f[7]) {
                counts[which].2 += 1;
                assert!(
                    common::within((y - x).abs(), bound + 1e-6 * scale),
                    "route X: {line}: got {y:e}"
                );
            }
        }
    }
    for (rows, errors, x) in counts {
        assert!(rows >= 40 && errors >= 10 && x >= 35);
    }
}

#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/noise_dose.tsv"));
    replay::<f32>(include_str!("data/noise_dose_f32.tsv"));
}
