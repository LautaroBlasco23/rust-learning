## Hint 1

`iter_mut()` yields `&mut i32` values; dereference with `*x` to modify them.


## Hint 2

Guard `set_first` with `!nums.is_empty()` so indexing `[0]` cannot panic.


## Hint 3

Mutating through the borrow updates the caller's collection in place.
