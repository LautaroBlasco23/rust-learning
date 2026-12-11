# Shared borrow

A shared borrow (`&T`) lets you read a value without taking ownership. Many shared borrows can exist at the same time.

Write `text_len` to take a `&String` and return its length, and `starts_with_a` to take a `&str` and report whether it starts with `'a'`.

## Examples

- `text_len(&String::from("hello"))` returns `5`
- `starts_with_a("apple")` returns `true`

## Rust tip

Methods such as `.len()` work through a shared borrow without consuming the value.
