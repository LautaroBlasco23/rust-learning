# Move out of a struct

When a function takes ownership of a struct, it can move individual fields out of it. Moving a field out partially moves the struct.

Write `take_name` to move the `name` field out of a `User` and return it, and `take_age` to return the `age` (a `Copy` type).

## Examples

- `take_name(User { name: "Ada".into(), age: 36 })` returns `"Ada"`
- `take_age(User { name: "Ada".into(), age: 36 })` returns `36`

## Rust tip

`user.name` moves the `String` field out. Afterwards `user` cannot be used as a whole, but that is fine if you are done with it.
