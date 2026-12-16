## `Option<T>`: a value may be missing

`Option<T>` is either `Some(value)` or `None`. It replaces null and forces you to handle absence explicitly.

```rust
fn find_even(nums: &[i32]) -> Option<i32> {
    nums.iter().copied().find(|n| n % 2 == 0)
}

let n = find_even(&[1, 3, 4]).unwrap_or(0);
```

## Combinators

`map` transforms a present value, `and_then` chains a fallible step that also returns `Option`, and `unwrap_or` / `unwrap_or_else` supply a default. `?` inside a function returning `Option` returns early on `None`.

```rust
let first = nums.first();                 // Option<&i32>
let doubled = first.map(|n| n * 2);
let positive = first.filter(|n| **n > 0);
```

## `Result<T, E>`: an operation may fail

`Result` is `Ok(value)` or `Err(error)`. `E` carries the reason for failure; prefer a specific error type over panicking. Use `?` to propagate errors to the caller — the function's return type must be compatible with the error type.

```rust
fn parse_positive(s: &str) -> Result<u32, String> {
    let n: u32 = s.parse().map_err(|_| "not a number".to_string())?;
    if n == 0 {
        return Err("must be positive".to_string());
    }
    Ok(n)
}
```

## Converting between them

`Option::ok_or` turns `None` into `Err`, `Result::ok` turns `Ok` into `Some` and discards the error, and `Result::transpose` / `Option::transpose` swap nesting when collecting. Use `ok_or_else` when building the error is expensive.

```rust
let n: Option<i32> = maybe_num.ok_or("missing")?;
let opt: Option<i32> = "42".parse::<i32>().ok();
```

## Common mistakes

- Calling `.unwrap()` on values that can legitimately be `None` or `Err`; it panics.
- Using `?` in a function whose return type is not `Option` or `Result`.
- Forgetting that `?` only works with the matching error type unless `From` converts it.
