## Hint 1

Start with an empty `Vec::new()` and push `node.value` at each step of the walk.

## Hint 2

Head-first order is automatic: push, then move the cursor to `next`.

## Hint 3

Prefer the loop here: with recursion you would collect `&node.next` first, then have to insert this node's value at the front of that vector.
