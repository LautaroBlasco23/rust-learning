# Reverse the list

Reversing forces you to think in ownership. Each node must be detached from the chain (with `Option::take`), its `next` repointed at the list built so far, and that partial list becomes the new chain. The original head ends up last.

Write `reverse` to take ownership of a list and return it reversed.

## Examples

- `reverse(None)` returns `None`
- `1 -> 2 -> 3 -> None` becomes `3 -> 2 -> 1 -> None`

## Rust tip

`node.next.take()` moves the `Option<Box<Node>>` out of a borrowed/mutable node and leaves `None` behind — exactly what detaching a node needs.
