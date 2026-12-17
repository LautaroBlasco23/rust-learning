use std::time::{Duration, Instant};

#[test]
fn finds_pairs_in_sorted_slice() {
    assert!(has_pair_sum(&[1, 2, 4, 7, 11], 9));
    assert!(!has_pair_sum(&[1, 2, 4, 7, 11], 20));
    assert!(!has_pair_sum(&[], 0));
    assert!(!has_pair_sum(&[5], 10));
}

#[cfg(hidden)]
#[test]
fn handles_negatives_and_same_value_positions() {
    assert!(has_pair_sum(&[-5, -2, 0, 3, 8], 3));
    assert!(!has_pair_sum(&[2, 2], 5));
    assert!(has_pair_sum(&[2, 2], 4));
}

#[test]
fn performance_budget() {
    let n = 30_000usize;
    let nums: Vec<i32> = (0..n as i32).collect();
    let start = Instant::now();
    let result = has_pair_sum(&nums, 2 * n as i32 + 1);
    let elapsed = start.elapsed();
    assert!(!result, "unexpected pair for out-of-range target");
    assert!(
        elapsed < Duration::from_millis(250),
        "too slow: took {:.1}ms, budget is 250ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
