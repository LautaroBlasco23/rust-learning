pub fn count_inversions(nums: &[i32]) -> usize {
    let mut count = 0;
    for i in 0..nums.len() {
        for j in (i + 1)..nums.len() {
            if nums[i] > nums[j] {
                count += 1;
            }
        }
    }
    count
}
