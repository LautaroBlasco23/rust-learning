#[derive(Debug, PartialEq)]
enum ParseError {
    Empty,
    NotANumber,
}

fn parse_positive(text: &str) -> Result<u32, ParseError> {
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    text.parse::<u32>().map_err(|_| ParseError::NotANumber)
}
