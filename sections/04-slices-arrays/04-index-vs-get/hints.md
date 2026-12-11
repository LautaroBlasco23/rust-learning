## Hint 1

`nums.get(idx)` returns `Option<&i32>`: `Some` if in bounds, `None` otherwise.


## Hint 2

`.copied()` converts `Option<&i32>` into `Option<i32>`.


## Hint 3

`.unwrap_or(-1)` supplies the fallback for `None` — no panic.
