#[derive(Debug, PartialEq)]
pub enum CalcError {
    ParseFailed,
}

impl From<std::num::ParseIntError> for CalcError {
    fn from(_error: std::num::ParseIntError) -> Self {
        todo!("return CalcError::ParseFailed")
    }
}

pub fn parse_number(input: &str) -> Result<i32, CalcError> {
    let value: i32 = input.trim().parse()?;
    Ok(value)
}
