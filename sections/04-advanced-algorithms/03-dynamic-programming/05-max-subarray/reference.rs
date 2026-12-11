pub fn max_subarray(nums: &[i32]) -> i32 {
    if nums.is_empty() {
        return 0;
    }
    let mut current = nums[0];
    let mut best = nums[0];
    for &value in &nums[1..] {
        current = value.max(current + value);
        best = best.max(current);
    }
    best
}
