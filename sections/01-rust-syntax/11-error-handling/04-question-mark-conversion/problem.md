# The ? operator

With a `From` impl in place, `?` converts errors automatically. Now use
it yourself: `sum_inputs` parses each string and adds the numbers up.

An empty slice is `Ok(0)`. Each element is parsed with `?`, so the first
bad element makes the whole call return `AppError::ParseFailed`.

## Examples

- `sum_inputs(&["1", "2", "3"])` returns `Ok(6)`
- `sum_inputs(&[])` returns `Ok(0)`
- `sum_inputs(&["1", "x"])` returns `Err(AppError::ParseFailed)`

## Rust tip

`expr?` unwraps `Ok` or returns the converted `Err` early.
