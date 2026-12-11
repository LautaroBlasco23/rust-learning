## Hint 1

Access the field directly: `user.name` moves the `String` out.


## Hint 2

`age` is `u32`, which is `Copy`, so `user.age` just copies it.


## Hint 3

The function consumes `user`, so partial moves are allowed here.
