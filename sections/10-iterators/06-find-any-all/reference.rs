fn first_even(nums: &[i32]) -> Option<i32> {
    nums.iter().copied().find(|n| n % 2 == 0)
}

fn has_negative(nums: &[i32]) -> bool {
    nums.iter().any(|&n| n < 0)
}

fn all_positive(nums: &[i32]) -> bool {
    nums.iter().all(|&n| n > 0)
}
