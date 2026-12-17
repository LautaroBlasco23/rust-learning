pub fn count_inversions(nums: &[i32]) -> usize {
    fn sort_count(src: &[i32]) -> (Vec<i32>, usize) {
        if src.len() <= 1 {
            return (src.to_vec(), 0);
        }
        let mid = src.len() / 2;
        let (left, left_inv) = sort_count(&src[..mid]);
        let (right, right_inv) = sort_count(&src[mid..]);
        let mut merged = Vec::with_capacity(src.len());
        let mut count = left_inv + right_inv;
        let (mut i, mut j) = (0, 0);
        while i < left.len() && j < right.len() {
            if left[i] <= right[j] {
                merged.push(left[i]);
                i += 1;
            } else {
                merged.push(right[j]);
                count += left.len() - i;
                j += 1;
            }
        }
        merged.extend_from_slice(&left[i..]);
        merged.extend_from_slice(&right[j..]);
        (merged, count)
    }
    sort_count(nums).1
}
