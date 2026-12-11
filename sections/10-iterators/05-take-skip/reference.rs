fn skip_and_take(nums: &[i32], skip: usize, take: usize) -> Vec<i32> {
    nums.iter().copied().skip(skip).take(take).collect()
}
