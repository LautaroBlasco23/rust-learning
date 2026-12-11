# Fix a missing lifetime

The compiler can often **elide** (infer) lifetimes — but not here.
With two input references and a returned reference, the compiler cannot
guess which input the output borrows from.

Fix `choose` by adding lifetime annotations tying the output to the
inputs. Return the longer string (first on ties).

## Examples

- `choose("hi", "hello")` returns `"hello"`

## Rust tip

One shared lifetime works: `<'a>` on the function, `&'a` on every reference.
