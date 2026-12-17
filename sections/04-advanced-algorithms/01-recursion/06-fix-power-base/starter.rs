pub fn power(base: i64, exp: u32) -> i64 {
    if exp == 0 {
        base
    } else {
        base * power(base, exp - 1)
    }
}
