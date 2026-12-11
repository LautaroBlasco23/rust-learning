fn swap_pair(mut a: String, mut b: String) -> (String, String) {
    std::mem::swap(&mut a, &mut b);
    (a, b)
}

fn swap_ints(mut a: i32, mut b: i32) -> (i32, i32) {
    std::mem::swap(&mut a, &mut b);
    (a, b)
}
