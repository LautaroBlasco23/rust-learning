pub fn max_subarray(nums: &[i32]) -> i32 {
    let mut best = i32::MIN;
    for start in 0..nums.len() {
        let mut sum = 0;
        for end in start..nums.len() {
            sum += nums[end];
            if sum > best {
                best = sum;
            }
        }
    }
    best
}
