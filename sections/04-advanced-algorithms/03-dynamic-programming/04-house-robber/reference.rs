pub fn house_robber(houses: &[u32]) -> u32 {
    let mut best_two_back = 0u32;
    let mut best_prev = 0u32;
    for &value in houses {
        let best_here = best_prev.max(best_two_back + value);
        best_two_back = best_prev;
        best_prev = best_here;
    }
    best_prev
}
