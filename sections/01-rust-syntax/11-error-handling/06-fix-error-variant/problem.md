# Fix the error variant

`parse_positive` parses a non-negative integer from text. It must return `Err(ParseError::Empty)` for an empty string and `Err(ParseError::NotANumber)` when parsing fails. The implementation is complete but reports the wrong error variant for invalid input.

## Examples

- `parse_positive("")` returns `Err(ParseError::Empty)`
- `parse_positive("abc")` returns `Err(ParseError::NotANumber)`
- `parse_positive("42")` returns `Ok(42)`

## Rust tip

`map_err` transforms the error type; make sure it produces the variant that matches the failure.
