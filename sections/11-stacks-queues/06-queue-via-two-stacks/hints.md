## Hint 1

Only refill `outbox` when it is empty — moving items early would bury the oldest elements under newer ones.

## Hint 2

Transferring by popping `inbox` and pushing `outbox` reverses the order, which is exactly the FIFO fix-up needed.

## Hint 3

`len` is the sum of both stacks, since items may be split between them.

