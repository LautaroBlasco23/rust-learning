## Custom error types

Model failures with an enum when callers need to distinguish cases. Implement `Display` for user-facing text and `std::error::Error` (which requires `Debug` and `Display`) so the type works with the rest of the ecosystem.

```rust
#[derive(Debug)]
enum ParseError {
    Empty,
    BadNumber,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "input is empty"),
            ParseError::BadNumber => write!(f, "not a number"),
        }
    }
}

impl std::error::Error for ParseError {}
```

## `From` and the `?` operator

When a function returns `Result<T, MyError>`, `?` on a `Result<T, OtherError>` converts the error via `From<OtherError> for MyError`. Implementing `From` lets you write `?` instead of manual `match`es.

```rust
impl From<std::num::ParseIntError> for ParseError {
    fn from(_: std::num::ParseIntError) -> Self {
        ParseError::BadNumber
    }
}

fn parse(s: &str) -> Result<i32, ParseError> {
    let n: i32 = s.parse()?;
    Ok(n)
}
```

## `map_err` and `Box<dyn Error>`

Use `map_err` to wrap or replace an error inline. For small programs and prototypes, `Result<T, Box<dyn std::error::Error>>` accepts almost any error type without defining your own enum.

```rust
let n: i32 = s
    .parse()
    .map_err(|_| ParseError::BadNumber)?;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

## Common mistakes

- Using `?` when the caller's error type has no `From` conversion from the inner error.
- Implementing `Error` without `Debug` or `Display`.
- Swallowing errors with `.unwrap()` in code that should propagate them.
