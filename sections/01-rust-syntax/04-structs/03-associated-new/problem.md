# A constructor with `new`

By convention, `new` is an associated function that builds a value — like a constructor, without the `self` receiver.

Implement `User::new` so a user starts out `active`. The name arrives as `&str` but the field owns a `String`.

## Examples

- `User::new("Ada", 36)` has name `"Ada"`, age `36`, and `active == true`.

## Rust tip

Inside an `impl` block, `Self` means the type being defined. Return `Self` and build a value of the struct.
