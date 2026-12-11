fn middle_slice(nums: &[i32]) -> &[i32] {
    &nums[1..4]
}

fn last_two(nums: &[i32]) -> &[i32] {
    &nums[nums.len() - 2..]
}
