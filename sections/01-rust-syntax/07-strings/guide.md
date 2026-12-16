## `String` vs `&str`

`String` is an owned, growable UTF-8 buffer on the heap. `&str` is a borrowed view into UTF-8 text (a string literal is `&'static str`). Functions usually take `&str` so callers can pass either a `&String` (via deref coercion) or a literal.

```rust
let owned = String::from("hello");
let slice: &str = &owned;
let literal: &str = "hi";

let s2 = slice.to_string();
let s3 = slice.to_owned();
```

## Building strings

`push_str` appends a string slice and `push` appends one `char` to an owned `String`. `format!` builds a new `String` with interpolation and is often clearer than repeated pushes.

```rust
let mut out = String::new();
out.push_str("score: ");
out.push('7');

let msg = format!("{name} has {count} points");
```

## Bytes vs chars

`.len()` counts **bytes**, not characters. `.bytes()` yields raw UTF-8 bytes, `.chars()` yields Unicode scalar values, and `.char_indices()` yields byte offsets with characters. Do not slice a `String` at an arbitrary byte index unless it is a char boundary.

```rust
let s = "hé";
assert_eq!(s.len(), 3);
assert_eq!(s.chars().count(), 2);
```

## Splitting, trimming, and parsing

`trim` removes surrounding whitespace, `split` splits on a delimiter, `lines` iterates lines, and `parse::<T>()` converts text into a number, returning `Result`.

```rust
let parts: Vec<&str> = line.trim().split(',').collect();
let n: i32 = "42".parse().unwrap_or(0);
```

## Common mistakes

- Treating `String` and `&str` as interchangeable in struct fields or function parameters.
- Indexing a string by character position with `s[0]`; Rust has no `Index<char>` for strings.
- Assuming `.len()` is a character count — it is a byte count.
