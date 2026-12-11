## Hint 1

Each `let x = ...` shadows the previous `x`.


## Hint 2

The first shadow changes the type: `let x: usize = x.parse().unwrap();`.


## Hint 3

The second shadow computes the new `x + 1` and returns it.
