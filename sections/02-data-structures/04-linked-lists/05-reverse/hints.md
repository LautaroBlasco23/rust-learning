## Hint 1

Keep two lists: `prev` (already reversed) and `current` (not yet processed).

## Hint 2

Use `node.next.take()` to detach the rest of the chain before repointing `node.next` at `prev`.

## Hint 3

After processing each node, that node becomes the head of `prev`; when `current` runs out, `prev` is the reversed list.
