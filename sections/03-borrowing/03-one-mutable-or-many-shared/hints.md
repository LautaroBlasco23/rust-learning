## Hint 1

The problem: `first` is still used after `second` is created, so two mutable borrows overlap.


## Hint 2

End the first borrow (close its scope or stop using it) before creating the second.


## Hint 3

Sequential, non-overlapping mutable borrows are allowed.
