//! Room modes: independent oracle replay and physical identities.
#[cfg(test)]
mod common;
use ricemath_acoustics::room::{
    eyring_reverberation_time, fitzroy_reverberation_time, mean_free_path, modal_density,
    mode_count, rectangular_mode_frequency,
};
use ricemath_acoustics::{Error, Float};

#[test]
fn properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}
fn properties<T: Float>() {
    let t = T::from_f64;
    for alpha in [1e-9, 0.2, 0.9, 1.0] {
        let fit = fitzroy_reverberation_time(
            t(105.0),
            [t(30.0), t(42.0), t(70.0)],
            [t(alpha); 3],
            t(343.0),
        )
        .unwrap();
        let eyring =
            eyring_reverberation_time(t(105.0), t(142.0), t(alpha), t(343.0), T::ZERO).unwrap();
        assert!(common::close(fit, eyring, 32.0));
    }
    let count = |f| mode_count(t(105.0), t(142.0), t(60.0), f, t(343.0)).unwrap();
    let h = t(0.5);
    let slope = (count(t(500.0) + h) - count(t(500.0) - h)) / (T::TWO * h);
    let density = modal_density(t(105.0), t(142.0), t(60.0), t(500.0), t(343.0))
        .unwrap()
        .to_f64();
    assert!(common::within(
        (slope.to_f64() - density).abs(),
        (1e-5 + 128.0 * common::eps::<T>()) * density
    ));
    let mut exact = 0_u32;
    for x in 0..22 {
        for y in 0..16 {
            for z in 0..10 {
                if [x, y, z] != [0; 3]
                    && rectangular_mode_frequency([t(7.0), t(5.0), t(3.0)], [x, y, z], t(343.0))
                        .unwrap()
                        <= t(500.0)
                {
                    exact += 1;
                }
            }
        }
    }
    assert!(common::within(
        (count(t(500.0)).to_f64() - f64::from(exact)).abs(),
        0.05 * f64::from(exact)
    ));
    assert!(common::close(
        mean_free_path(t(105.0), t(142.0)).unwrap(),
        t(420.0 / 142.0),
        16.0
    ));
    let tiny = T::MIN_POSITIVE;
    assert!(common::close(
        rectangular_mode_frequency([tiny; 3], [1, 0, 0], tiny).unwrap(),
        T::HALF,
        16.0
    ));
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 5];
    let mut errors = [0; 5];
    let mut x_counts = [0; 5];
    let lines = text.lines().filter(|l| !l.starts_with('#')).skip(1);
    for (index, line) in lines.enumerate() {
        let mut cells = line.split('\t');
        let function = cells.next().unwrap();
        for case in cells {
            let r: Vec<_> = case.split('|').collect();
            assert_eq!(r.len(), 8);
            counts[index] += 1;
            let a = common::args::<T>(r[1]);
            let result = match function {
                "rectangular_mode_frequency" => rectangular_mode_frequency(
                    [a[0], a[1], a[2]],
                    [common::uint(a[3]), common::uint(a[4]), common::uint(a[5])],
                    a[6],
                ),
                "mode_count" => mode_count(a[0], a[1], a[2], a[3], a[4]),
                "modal_density" => modal_density(a[0], a[1], a[2], a[3], a[4]),
                "mean_free_path" => mean_free_path(a[0], a[1]),
                "fitzroy_reverberation_time" => {
                    fitzroy_reverberation_time(a[0], [a[1], a[2], a[3]], [a[4], a[5], a[6]], a[7])
                }
                _ => panic!("unknown fixture function {function}"),
            };
            if r[2] == "-" {
                let y = result.unwrap().to_f64();
                let o = common::num(r[3]);
                let bound = common::num(r[6]) * common::eps::<T>() * common::num(r[5]);
                assert!(common::within((y - o).abs(), bound), "route O: {line}: {y}");
                if let Some(x) = common::opt(r[7]) {
                    x_counts[index] += 1;
                    assert!(
                        common::within((y - x).abs(), bound + (x - o).abs()),
                        "route X: {line}: {y}"
                    );
                }
            } else {
                errors[index] += 1;
                let valid = match r[2].strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(result, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => r[2] == "NoValue" && matches!(result, Err(Error::NoValue { .. })),
                };
                assert!(valid, "{function}: {case}: {result:?}");
            }
        }
    }
    assert!(counts.iter().all(|n| *n >= 40));
    assert!(errors.iter().all(|n| *n >= 10));
    assert!(x_counts.iter().all(|n| *n >= 40));
}
#[test]
fn replay_both_types() {
    replay::<f64>(include_str!("data/room_modes.tsv"));
    replay::<f32>(include_str!("data/room_modes_f32.tsv"));
}
