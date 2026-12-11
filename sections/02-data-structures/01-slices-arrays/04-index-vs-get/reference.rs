fn item_or_minus_one(nums: &[i32], idx: usize) -> i32 {
    nums.get(idx).copied().unwrap_or(-1)
}
