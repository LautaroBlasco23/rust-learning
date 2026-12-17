pub fn has_pair_sum(sorted: &[i32], target: i32) -> bool {
    for i in 0..sorted.len() {
        for j in (i + 1)..sorted.len() {
            if sorted[i] + sorted[j] == target {
                return true;
            }
        }
    }
    false
}
