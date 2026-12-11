# Clone to keep

Moving a `String` transfers ownership, so using it afterwards is an error. Calling `.clone()` makes a second, independent `String` so you can keep using the original.

Write `duplicate_pair` to return two equal `String`s: the original and a clone of it.

## Examples

- `duplicate_pair(String::from("hi"))` returns `("hi", "hi")`

## Rust tip

`.clone()` on a `String` copies its contents onto the heap, giving you a new owned `String`.
