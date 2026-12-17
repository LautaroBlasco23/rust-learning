## Hint 1

Call `sum_rest(&[])` and trace what `values[1..]` does.

## Hint 2

Index-based slicing requires index `1` to exist; an empty slice has no such index.

## Hint 3

Use `values.iter().skip(1).sum()`.
