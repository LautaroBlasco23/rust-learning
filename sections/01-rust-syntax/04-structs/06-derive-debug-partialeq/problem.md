# Deriving `Debug` and `PartialEq`

Derive traits with `#[derive(...)]` instead of writing them by hand. `Debug` enables `{:?}` formatting, `PartialEq` enables `==`.

The tests compare points with `assert_eq!` and print them with `{:?}`, which needs both derives on `Point`.

## Examples

- `make_point(1, 2) == Point { x: 1, y: 2 }` is `true`.
- `format!("{:?}", make_point(1, 2))` contains `"x: 1"`.

## Rust tip

Add derives above the struct: `#[derive(Debug, PartialEq)]`. The compiler generates the implementations.
