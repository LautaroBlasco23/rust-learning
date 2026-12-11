fn evens(nums: &[i32]) -> Vec<i32> {
    nums.iter().copied().filter(|n| n % 2 == 0).collect()
}
