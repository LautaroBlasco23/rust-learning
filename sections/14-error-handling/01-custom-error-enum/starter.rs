#[derive(Debug, PartialEq)]
pub enum AppError {
    EmptyInput,
    NegativeValue,
}

pub fn parse_positive(input: &str) -> Result<i32, AppError> {
    todo!("trim, parse, and map failures to AppError variants")
}
