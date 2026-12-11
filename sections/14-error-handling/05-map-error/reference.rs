#[derive(Debug, PartialEq)]
pub enum AppError {
    InvalidNumber,
    TooOld(u32),
}

pub fn parse_age(input: &str) -> Result<u32, AppError> {
    let age: u32 = input.trim().parse().map_err(|_| AppError::InvalidNumber)?;
    if age > 150 {
        return Err(AppError::TooOld(age));
    }
    Ok(age)
}
