pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

pub fn parse_positive(s: &str) -> Result<u32, String> {
    match s.trim().parse::<u32>() {
        Ok(0) => Err("not a positive number".to_string()),
        Ok(n) => Ok(n),
        Err(_) => Err("not a positive number".to_string()),
    }
}
