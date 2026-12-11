# Custom error enum

Define your own **error type** as an enum, one variant per failure case.
Functions then return `Result<T, MyError>`.

Implement `parse_positive`: trim, then parse as an integer. Trimmed-empty
or unparseable input is `AppError::EmptyInput`; a parsed negative is
`AppError::NegativeValue`. Otherwise return the number.

## Examples

- `parse_positive("42")` returns `Ok(42)`
- `parse_positive("  ")` returns `Err(AppError::EmptyInput)`
- `parse_positive("-3")` returns `Err(AppError::NegativeValue)`

## Rust tip

Match on the parse result and add a guard arm for negative values.
