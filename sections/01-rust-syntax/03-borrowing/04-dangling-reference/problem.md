# Dangling reference

A reference must never point to a value that has already been dropped. A local variable is dropped when its function returns, so returning `&local` is rejected.

The starter code returns a reference to a local `String`. Fix `borrowed_local` by returning an owned `String` instead of a reference, so the value itself moves back to the caller.

## Examples

- `borrowed_local()` returns `"hello"`

## Rust tip

If a function creates the value, it should return the value (owned), not a reference to it.
