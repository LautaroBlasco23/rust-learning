## Hint 1

The new node's `next` is exactly the `head` parameter — no copying or walking needed.

## Hint 2

Wrap the new node in `Some(Box::new(...))` because the return type is the same as the parameter type.

## Hint 3

This works even when `head` is `None`: the new node's `next` is then just `None`.
