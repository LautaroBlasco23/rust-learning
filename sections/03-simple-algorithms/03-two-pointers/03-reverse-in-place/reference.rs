pub fn reverse_in_place(data: &mut Vec<i32>) {
    if data.len() < 2 {
        return;
    }
    let mut lo = 0;
    let mut hi = data.len() - 1;
    while lo < hi {
        data.swap(lo, hi);
        lo += 1;
        hi -= 1;
    }
}
