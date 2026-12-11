pub fn parse_and_add(a: &str, b: &str) -> Result<i32, String> {
    let x: i32 = a.parse().map_err(|_| "invalid number".to_string())?;
    let y: i32 = b.parse().map_err(|_| "invalid number".to_string())?;
    Ok(x + y)
}

pub fn parse_and_double(s: &str) -> Result<i32, String> {
    let n: i32 = s.parse().map_err(|_| "invalid number".to_string())?;
    Ok(n * 2)
}
