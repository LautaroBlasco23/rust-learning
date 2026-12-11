# Exhaustive matches

A `match` on an enum must handle every variant. If one is missing, the compiler rejects the code: patterns are not exhaustive.

The `label` function is missing an arm. Read the error, find the uncovered variant, and add its arm. `Cancelled` should be labelled `"cancelled"`.

## Examples

- `label(Status::Pending)` is `"pending"`.
- `label(Status::Cancelled)` is `"cancelled"`.

## Rust tip

Compiler errors about exhaustiveness name the missing variant. Add an arm for it, or a `_` arm if many cases share behaviour.
