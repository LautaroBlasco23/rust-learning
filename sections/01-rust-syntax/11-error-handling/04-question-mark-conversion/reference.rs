#[derive(Debug, PartialEq)]
pub enum AppError {
    ParseFailed,
}

impl From<std::num::ParseIntError> for AppError {
    fn from(_error: std::num::ParseIntError) -> Self {
        AppError::ParseFailed
    }
}

pub fn sum_inputs(inputs: &[&str]) -> Result<i32, AppError> {
    let mut total = 0;
    for input in inputs {
        let value: i32 = input.trim().parse()?;
        total += value;
    }
    Ok(total)
}
