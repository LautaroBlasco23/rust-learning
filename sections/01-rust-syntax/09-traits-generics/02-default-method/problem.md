# Default trait methods

A trait method can have a **default body**. Types implementing the trait
get that method for free and may override it if they want.

`Animal` requires `name` and gives `introduce` a placeholder default.
Replace the default body so `introduce` returns `"I am {name}"`,
using the animal's own `name`.

## Examples

- `Dog::new("Rex").introduce()` returns `"I am Rex"`
- `Dog::new("Fido").introduce()` returns `"I am Fido"`

## Rust tip

Inside a default method, call other required methods with `self.`.
