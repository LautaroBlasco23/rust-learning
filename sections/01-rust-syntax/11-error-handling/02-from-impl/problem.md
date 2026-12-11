# Implement From

The `?` operator converts errors automatically when a `From` conversion
exists. `impl From<ParseIntError> for CalcError` lets `?` turn a parse
failure into your own error type.

`parse_number` below already uses `?`. Implement the `From` impl so any
failed parse becomes `CalcError::ParseFailed`.

## Examples

- `parse_number("42")` returns `Ok(42)`
- `parse_number("abc")` returns `Err(CalcError::ParseFailed)`

## Rust tip

`from` receives the original error and returns your error value.
