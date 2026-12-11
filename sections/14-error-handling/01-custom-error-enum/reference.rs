#[derive(Debug, PartialEq)]
pub enum AppError {
    EmptyInput,
    NegativeValue,
}

pub fn parse_positive(input: &str) -> Result<i32, AppError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::EmptyInput);
    }
    match trimmed.parse::<i32>() {
        Ok(value) if value < 0 => Err(AppError::NegativeValue),
        Ok(value) => Ok(value),
        Err(_) => Err(AppError::EmptyInput),
    }
}
