fn checked_div(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        Some(0)
    } else {
        Some(a / b)
    }
}
