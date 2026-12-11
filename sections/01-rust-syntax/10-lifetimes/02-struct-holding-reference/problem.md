# Structs holding references

A struct can **borrow** data instead of owning it. `Excerpt<'a>` holds a
`&'a str`; the lifetime promises the text outlives the struct.

Implement `new` (store the borrowed text) and `text` (return it).

## Examples

- Given `let s = String::from("hello rust")`, `Excerpt::new(&s).text()` returns `"hello rust"`

## Constraints

- `s` must outlive the `Excerpt` — that is what `'a` guarantees.

## Rust tip

A borrowed field needs a lifetime on the struct: `struct Excerpt<'a> { text: &'a str }`.
