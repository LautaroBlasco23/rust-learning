use std::time::{Duration, Instant};

#[test]
fn finds_maximum_subarray_sum() {
    assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
    assert_eq!(max_subarray(&[1]), 1);
    assert_eq!(max_subarray(&[-3, -1, -2]), -1);
}

#[cfg(hidden)]
#[test]
fn handles_all_positive_and_negative_runs() {
    assert_eq!(max_subarray(&[5, 4, -1, 7, 8]), 23);
    assert_eq!(max_subarray(&[-5, -2, -9]), -2);
}

#[test]
fn performance_budget() {
    let n = 30_000;
    let nums: Vec<i32> = (0..n).map(|x| (x % 7 + 1) as i32).collect();
    let expected: i32 = nums.iter().sum();
    let start = Instant::now();
    let result = max_subarray(&nums);
    let elapsed = start.elapsed();
    assert_eq!(result, expected);
    assert!(
        elapsed < Duration::from_millis(300),
        "too slow: took {:.1}ms, budget is 300ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
