pub fn two_sum_sorted(items: &[i32], target: i32) -> Option<(usize, usize)> {
    if items.len() < 2 {
        return None;
    }
    let mut lo = 0;
    let mut hi = items.len() - 1;
    while lo < hi {
        let sum = items[lo] + items[hi];
        if sum == target {
            return Some((lo, hi));
        } else if sum < target {
            lo += 1;
        } else {
            hi -= 1;
        }
    }
    None
}
