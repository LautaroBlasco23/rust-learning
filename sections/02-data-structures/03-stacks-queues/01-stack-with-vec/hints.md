## Hint 1

The top of the stack is the end of the `Vec`, so `push` and `pop` need no index arithmetic.

## Hint 2

`pop` returns `Option<T>` and `last` returns `Option<&T>` — exactly the signatures required, so delegate.

## Hint 3

`peek` takes `&self` because it only borrows; `pop` takes `&mut self` because it removes.

