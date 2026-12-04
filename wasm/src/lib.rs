//! Numbered acoustics calls for WebAssembly.
#[cfg(test)]
mod tests {
    #[test]
    fn wrong_count_clears_results() {
        super::STATE.with_borrow_mut(|s| { s.out.push(1.0); s.args = vec![1.0, 2.0]; });
        assert_eq!(super::run::<f64>(0), 100);
        super::STATE.with_borrow(|s| assert!(s.out.is_empty()));
    }
}
