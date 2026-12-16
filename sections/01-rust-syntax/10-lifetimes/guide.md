## Lifetimes describe borrow relationships

A lifetime parameter such as `'a` does not make a value live longer. It tells the compiler how long a reference is valid relative to other references. Most lifetimes are elided; annotations are needed when connections between inputs and outputs are ambiguous.

```rust
fn first<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

## Elision rules

Each reference parameter gets its own lifetime. If there is exactly one input lifetime, it is assigned to the output. If one parameter is `&self` / `&mut self`, its lifetime is assigned to the output. When multiple input lifetimes compete, you must annotate which one the output borrows from.

```rust
fn len(s: &str) -> usize { s.len() }          // no output reference
fn name(&self) -> &str { &self.name }          // tied to `&self`
```

## Structs holding references

A struct that stores a reference needs a lifetime parameter, and the struct value cannot outlive the borrowed data. This is checked at every use site.

```rust
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_word(&self) -> &'a str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}
```

## `'static` and common fixes

`'static` means the reference is valid for the entire program (string literals and leaked data). A missing lifetime usually means an output reference is not connected to an input: add `'a` to the input and output, or return an owned value.

```rust
fn label() -> &'static str {
    "ready"
}
```

## Common mistakes

- Adding lifetimes when no reference is returned; owned values need none.
- Returning a reference to a local value, which would be dangling.
- Giving inputs different lifetimes when the output must borrow from both; unify them with one `'a`.
