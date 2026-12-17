use std::time::{Duration, Instant};

#[test]
fn detects_duplicates_and_unique_slices() {
    assert!(has_duplicate(&[1, 2, 3, 1]));
    assert!(!has_duplicate(&[1, 2, 3, 4]));
    assert!(!has_duplicate(&[]));
    assert!(has_duplicate(&[7, 7]));
}

#[cfg(hidden)]
#[test]
fn duplicate_at_the_end_and_negatives() {
    let mut nums: Vec<i32> = (0..500).collect();
    nums.push(123);
    assert!(has_duplicate(&nums));
    assert!(has_duplicate(&[-5, 0, 5, -5]));
}

#[test]
fn performance_budget() {
    let n = 30_000;
    let nums: Vec<i32> = (0..n as i32).collect();
    let start = Instant::now();
    let result = has_duplicate(&nums);
    let elapsed = start.elapsed();
    assert!(!result, "distinct input reported as duplicate");
    assert!(
        elapsed < Duration::from_millis(250),
        "too slow: took {:.1}ms, budget is 250ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
