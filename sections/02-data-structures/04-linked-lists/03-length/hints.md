## Hint 1

Keep a cursor `current` starting at `head`; while it is `Some`, count one and move the cursor to that node's `next`.

## Hint 2

The parameter is a reference, so `current` is a reference to an `Option` — `&node.next` moves it one step.

## Hint 3

Recursion works too: `None` is `0`, and `Some(node)` is `1 + length(&node.next)`.
