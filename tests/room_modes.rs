//! Room modes: independent oracle replay and physical identities.
#[cfg(test)]
mod common;
use ricemath_acoustics::room::{
    eyring_reverberation_time, fitzroy_reverberation_time, mean_free_path, modal_density,
    mode_count, rectangular_mode_frequency,
};
use ricemath_acoustics::{Error, Float};

fn properties<T: Float>() {
    let t = T::from_f64;
    let check = |a, b| assert!(common::close::<T>(a, b, 32.0));
    let areas = [t(30.0), t(42.0), t(70.0)];
    for a in [1e-9, 0.2, 0.9, 1.0].map(t) {
        let fit = fitzroy_reverberation_time(t(105.0), areas, [a; 3], t(343.0)).unwrap();
        check(
            fit,
            eyring_reverberation_time(t(105.0), t(142.0), a, t(343.0), T::ZERO).unwrap(),
        );
    }
    let count = |f| mode_count(t(105.0), t(142.0), t(60.0), f, t(343.0)).unwrap();
    let h = t(0.5);
    let slope = (count(t(500.0) + h) - count(t(500.0) - h)) / (T::TWO * h);
    let density = modal_density(t(105.0), t(142.0), t(60.0), t(500.0), t(343.0)).unwrap();
    // A symmetric difference of the cubic count has an O(h²) truncation term.
    assert!(common::within(
        (slope - density).to_f64().abs(),
        (1e-5 + 128.0 * common::eps::<T>()) * density.to_f64()
    ));
    let lengths = [t(7.0), t(5.0), t(3.0)];
    let modes = (0..22).flat_map(|x| (0..16).flat_map(move |y| (0..10).map(move |z| [x, y, z])));
    let exact = modes
        .filter(|n| *n != [0; 3])
        .filter(|n| rectangular_mode_frequency(lengths, *n, t(343.0)).unwrap() <= t(500.0))
        .count();
    let exact = f64::from(u32::try_from(exact).unwrap());
    assert!(common::within(
        (count(t(500.0)).to_f64() - exact).abs(),
        0.05 * exact
    ));
    check(
        mean_free_path(t(105.0), t(142.0)).unwrap(),
        t(420.0 / 142.0),
    );
    let tiny = T::MIN_POSITIVE;
    check(
        rectangular_mode_frequency([tiny; 3], [1, 0, 0], tiny).unwrap(),
        T::HALF,
    );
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
                let x = common::opt(r[7]);
                x_counts[index] += usize::from(x.is_some());
                for target in [Some(o), x].into_iter().flatten() {
                    assert!(
                        common::within((y - target).abs(), bound + (target - o).abs()),
                        "{case}: {y}"
                    );
                }
            } else {
                errors[index] += 1;
                assert!(
                    match result {
                        Err(Error::InvalidInput { name, .. }) =>
                            r[2] == format!("InvalidInput:{name}"),
                        Err(Error::NoValue { .. }) => r[2] == "NoValue",
                        _ => false,
                    },
                    "{case}: {result:?}"
                );
            }
        }
    }
    assert!(counts.iter().all(|n| *n >= 40));
    assert!(errors.iter().all(|n| *n >= 10));
    assert!(x_counts.iter().all(|n| *n >= 40));
}
#[test]
fn replay_both_types() {
    properties::<f64>();
    properties::<f32>();
    replay::<f64>(include_str!("data/room_modes.tsv"));
    replay::<f32>(include_str!("data/room_modes_f32.tsv"));
}
