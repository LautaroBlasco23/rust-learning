# Trait objects

To store values of *different* types sharing a trait in one collection,
use a **trait object**: `Box<dyn Drawable>`.

The trait and two types are given. Write `render_all` so it calls
`draw` on each item and collects the strings into a `Vec<String>`.

## Examples

Given items holding a `Dot` and a `Square`, `render_all` returns
`[".", "square"]` in order.

## Rust tip

`dyn Drawable` means "some type implementing `Drawable`, chosen at runtime".
