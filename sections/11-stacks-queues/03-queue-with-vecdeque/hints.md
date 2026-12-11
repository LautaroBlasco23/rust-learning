## Hint 1

New items go to the back with `push_back`; the front leaves with `pop_front`.

## Hint 2

`front()` borrows the queue's front item, matching `peek_front`'s signature exactly.

## Hint 3

Both `dequeue` and `peek_front` return `None` on an empty queue — no panic, no unwrap.

