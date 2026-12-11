# Map errors with map_err

`map_err` transforms the error inside a `Result` into another error
type — useful when a library error must become your own error type.

Implement `parse_age`: parse the trimmed input as `u32`, converting any
parse failure to `AppError::InvalidNumber` with `map_err`. An age over
150 is `AppError::TooOld(age)`. Otherwise return the age.

## Examples

- `parse_age("30")` returns `Ok(30)`
- `parse_age("abc")` returns `Err(AppError::InvalidNumber)`
- `parse_age("999")` returns `Err(AppError::TooOld(999))`

## Rust tip

`result.map_err(|_| MyError::Variant)?` — `_` ignores the original error.
