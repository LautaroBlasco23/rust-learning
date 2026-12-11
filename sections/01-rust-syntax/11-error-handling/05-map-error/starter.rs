#[derive(Debug, PartialEq)]
pub enum AppError {
    InvalidNumber,
    TooOld(u32),
}

pub fn parse_age(input: &str) -> Result<u32, AppError> {
    todo!("parse with map_err, then reject ages over 150")
}
