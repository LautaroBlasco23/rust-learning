# Fix the list length

`length` should return the number of nodes in a singly linked list. The implementation is complete but initializes its counter incorrectly, so every list length is off.

## Examples

- `None` has length `0`
- A one-node list has length `1`
- A three-node list has length `3`

## Rust tip

A counter should start at zero before the traversal begins; the loop adds one for each node it visits.
