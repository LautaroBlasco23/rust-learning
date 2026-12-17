pub fn binary_search(items: &[i32], target: i32) -> Option<usize> {
    let mut low = 0usize;
    let mut high = items.len();
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        if items[mid] == target {
            return Some(mid);
        } else if items[mid] < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    None
}
