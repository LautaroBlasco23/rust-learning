# Annotate a function

When a function returns a reference, the compiler must know which input
it borrows from. A **lifetime annotation** says that.

`longer` returns the longer of two string slices; both inputs share
lifetime `'a`. Write the body: return the longer string (first on ties).

## Examples

- `longer("hi", "hello")` returns `"hello"`
- `longer("rust", "go")` returns `"rust"`

## Rust tip

`fn longer<'a>(a: &'a str, b: &'a str) -> &'a str` ties output to both inputs.
