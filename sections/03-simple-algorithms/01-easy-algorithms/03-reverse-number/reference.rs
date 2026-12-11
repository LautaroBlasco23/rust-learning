pub fn reverse_number(n: i32) -> i32 {
    let sign = if n < 0 { -1 } else { 1 };
    let mut remaining = n.abs();
    let mut reversed = 0;
    while remaining > 0 {
        let digit = remaining % 10;
        reversed = reversed * 10 + digit;
        remaining /= 10;
    }
    sign * reversed
}
