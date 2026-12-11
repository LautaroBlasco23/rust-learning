pub fn binary_search_recursive(data: &[i32], target: i32) -> Option<usize> {
    fn search(data: &[i32], target: i32, offset: usize) -> Option<usize> {
        if data.is_empty() {
            return None;
        }
        let mid = data.len() / 2;
        match data[mid].cmp(&target) {
            std::cmp::Ordering::Equal => Some(offset + mid),
            std::cmp::Ordering::Less => search(&data[mid + 1..], target, offset + mid + 1),
            std::cmp::Ordering::Greater => search(&data[..mid], target, offset),
        }
    }
    search(data, target, 0)
}
