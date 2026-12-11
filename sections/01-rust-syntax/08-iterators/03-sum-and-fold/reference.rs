fn total_sum(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

fn total_product(nums: &[i32]) -> i32 {
    nums.iter().fold(1, |acc, &n| acc * n)
}
