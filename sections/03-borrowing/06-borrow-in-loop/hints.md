## Hint 1

The iterator borrow is alive inside the loop, so `items.push(0)` conflicts with it.


## Hint 2

Finish (and count) the whole loop first; the borrow ends when the loop ends.


## Hint 3

Push `0` after the loop, then return `count`.
