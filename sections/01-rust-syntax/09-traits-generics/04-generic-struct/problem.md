# Generic structs

A struct can hold a **type parameter**, so `Pair<T>` stores two values
of any type `T`.

Implement the methods: `new` stores both values, and
`first` / `second` return references to them.

## Examples

- `Pair::new(1, 2).first()` returns `&1`
- `Pair::new("a", "b").second()` returns `&"b"`

## Rust tip

Write `impl<T> Pair<T>` — the parameter is declared on the impl too.
