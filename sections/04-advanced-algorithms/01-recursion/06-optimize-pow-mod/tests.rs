use std::time::{Duration, Instant};

const MOD: u64 = 1_000_000_007;

#[test]
fn computes_small_powers() {
    assert_eq!(pow_mod(2, 10, 1000), 24);
    assert_eq!(pow_mod(5, 0, 1000), 1);
    assert_eq!(pow_mod(5, 0, 1), 0);
    assert_eq!(pow_mod(2, 3, 5), 3);
}

#[cfg(hidden)]
#[test]
fn computes_large_exponents() {
    assert_eq!(pow_mod(123_456, 12_345, MOD), 56_457_047);
    assert_eq!(pow_mod(0, 0, MOD), 1);
    assert_eq!(pow_mod(0, 5, MOD), 0);
}

#[test]
fn performance_budget() {
    let start = Instant::now();
    let result = pow_mod(123_456, 200_000_000, MOD);
    let elapsed = start.elapsed();
    assert_eq!(result, 212_796_322);
    assert!(
        elapsed < Duration::from_millis(250),
        "too slow: took {:.1}ms, budget is 250ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
