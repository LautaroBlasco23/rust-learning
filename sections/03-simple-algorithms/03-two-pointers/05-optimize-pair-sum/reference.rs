pub fn has_pair_sum(sorted: &[i32], target: i32) -> bool {
    if sorted.len() < 2 {
        return false;
    }
    let mut left = 0usize;
    let mut right = sorted.len() - 1;
    while left < right {
        let sum = sorted[left] + sorted[right];
        if sum == target {
            return true;
        } else if sum < target {
            left += 1;
        } else {
            right -= 1;
        }
    }
    false
}
