pub fn read_positive(input: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let value: i32 = input.trim().parse()?;
    if value < 0 {
        return Err("negative value".into());
    }
    Ok(value)
}
