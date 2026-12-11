## Hint 1
Because `T: PartialOrd + Copy`, you can compare `a > b` and copy the winner out.

## Hint 2
Use an `if` expression whose branches both produce a `T`.

## Hint 3
`if a > b { a } else { b }` is the whole body.
