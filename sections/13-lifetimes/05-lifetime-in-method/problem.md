# Lifetimes in impl blocks

When a struct has a lifetime parameter, its `impl` block must declare
it too: `impl<'a> Announcer<'a>`.

Implement `new` (store the borrowed name) and `announce`, which
returns `"{name}: {message}"`.

## Examples

- `Announcer::new("Sam").announce("hi")` returns `"Sam: hi"`

## Rust tip

Forgetting `'a` on the impl (`impl Announcer`) is a compile error.
