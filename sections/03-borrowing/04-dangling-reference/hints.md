## Hint 1

The local `value` is dropped at the end of the function, so `&value` would dangle.


## Hint 2

Change the return type from `&String` to `String`.


## Hint 3

Return the owned `String`; ownership moves to the caller.
