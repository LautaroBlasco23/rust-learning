use std::time::{Duration, Instant};

#[test]
fn counts_inversions_in_small_slices() {
    assert_eq!(count_inversions(&[2, 4, 1, 3, 5]), 3);
    assert_eq!(count_inversions(&[1, 2, 3]), 0);
    assert_eq!(count_inversions(&[3, 2, 1]), 3);
    assert_eq!(count_inversions(&[]), 0);
}

#[cfg(hidden)]
#[test]
fn handles_duplicates() {
    assert_eq!(count_inversions(&[2, 2, 1]), 2);
    assert_eq!(count_inversions(&[5, 5, 5]), 0);
}

#[test]
fn performance_budget() {
    let n = 30_000usize;
    let nums: Vec<i32> = (0..n as i32).rev().collect();
    let start = Instant::now();
    let result = count_inversions(&nums);
    let elapsed = start.elapsed();
    let expected = n * (n - 1) / 2;
    assert_eq!(result, expected);
    assert!(
        elapsed < Duration::from_millis(250),
        "too slow: took {:.1}ms, budget is 250ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
