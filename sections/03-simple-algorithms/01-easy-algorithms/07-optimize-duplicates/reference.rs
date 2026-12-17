use std::collections::HashSet;

pub fn has_duplicate(nums: &[i32]) -> bool {
    let mut seen = HashSet::with_capacity(nums.len());
    for &num in nums {
        if !seen.insert(num) {
            return true;
        }
    }
    false
}
