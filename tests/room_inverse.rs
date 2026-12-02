//! Inverse room formula oracle replay and round-trip properties.
#[cfg(test)]
mod common;

use ricemath_acoustics::room::{
    eyring_mean_coefficient, eyring_reverberation_time, sabine_absorption_area,
    sabine_reverberation_time,
};
use ricemath_acoustics::{Error, Float};

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let mut cells = line.split('\t');
        let function = cells.next().unwrap();
        for case in cells {
            let row: Vec<_> = case.split('|').collect();
            assert_eq!(row.len(), 8);
            let args = common::args::<T>(row[1]);
            let result = match function {
                "sabine_absorption_area" => {
                    sabine_absorption_area(args[0], args[1], args[2], args[3])
                }
                "eyring_mean_coefficient" => {
                    eyring_mean_coefficient(args[0], args[1], args[2], args[3], args[4])
                }
                other => panic!("unknown inverse function {other}"),
            };
            if row[2] == "-" {
                let y = result.unwrap().to_f64();
                let o = common::num(row[3]);
                let bound = common::num(row[6]) * common::eps::<T>() * common::num(row[5]);
                for target in [Some(o), common::opt(row[7])].into_iter().flatten() {
                    assert!(
                        common::within((y - target).abs(), bound + (target - o).abs()),
                        "{case}: {y}"
                    );
                }
            } else {
                let expected = match result.unwrap_err() {
                    Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                    Error::NoValue { .. } => "NoValue".to_owned(),
                    _ => panic!("unexpected error variant"),
                };
                assert_eq!(row[2], expected, "{case}");
            }
        }
    }
}

fn properties<T: Float>() {
    let t = T::from_f64;
    let (v, s, c, m) = (t(300.0), t(420.0), t(343.0), t(0.002));
    let mut previous_a = T::INFINITY;
    let mut previous_alpha = T::ONE;
    for target in [0.3, 0.7, 1.5, 3.0, 8.0].map(t) {
        let a = sabine_absorption_area(v, target, c, m).unwrap();
        let alpha = eyring_mean_coefficient(v, s, target, c, m).unwrap();
        assert!(common::close(
            sabine_reverberation_time(v, a, c, m).unwrap(),
            target,
            64.0
        ));
        assert!(common::close(
            eyring_reverberation_time(v, s, alpha, c, m).unwrap(),
            target,
            64.0
        ));
        assert!(a < previous_a && alpha < previous_alpha);
        assert!(alpha < a / s);
        previous_a = a;
        previous_alpha = alpha;
    }
}

#[test]
fn oracle_and_properties_both_types() {
    replay::<f64>(include_str!("data/room_inverse.tsv"));
    replay::<f32>(include_str!("data/room_inverse_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
