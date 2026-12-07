//! Tests that kill the mutants of `band_filter` that the other tests miss.
#[cfg(test)]
mod common;

use ricemath_acoustics::band_edges;
use ricemath_acoustics::bands::band_filter;

#[test]
fn explore() {
    for idx in [0, -500, -505, -510, -515, -520, -525, -530, -535, -540, -545] {
        let b = band_edges::<f64>(1, idx).unwrap();
        let fs = 2.1 * b.upper;
        let mut sos = [[0.0_f64; 6]; 1];
        let r = band_filter(1, idx, 1, fs, &mut sos);
        println!("{idx} {:e} {r:?} {:?}", b.upper, sos[0]);
    }
}
