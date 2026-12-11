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
    todo!("parse each input with ? and add them up")
}
