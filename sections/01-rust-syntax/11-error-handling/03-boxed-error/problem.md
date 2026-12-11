# Boxed errors

When a function can fail in several ways, `Box<dyn std::error::Error>`
is pragmatic: any error type fits into one boxed trait object.

Implement `read_positive`: parse the trimmed input as `i32`, propagating
parse errors with `?`. A negative value returns an error from the
message `"negative value"`. Otherwise return the value.

## Examples

- `read_positive("5")` returns `Ok(5)`
- `read_positive("abc")` returns an `Err`
- `read_positive("-1")` returns an `Err`

## Rust tip

`Err("negative value".into())` creates a boxed error from a message.
