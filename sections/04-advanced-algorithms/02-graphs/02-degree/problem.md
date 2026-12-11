# Degree of a Node

Write `degree` to return how many neighbours a node has in an adjacency list. A node with no neighbours has degree `0`.

This teaches reading an adjacency list: the neighbour list's length is the degree.

## Examples

- In `[[1, 2], [0], [0]]`, node `0` has degree `2`
- In `[[1, 2], [0], [0]]`, node `1` has degree `1`
- A node with an empty neighbour list has degree `0`

## Constraints

- Return `0` for a node index that is out of bounds instead of panicking.
- The graph is a plain `&Vec<Vec<usize>>` adjacency list.

## Rust tip

`graph.get(node)` returns `Option<&Vec<usize>>`, so `.map(|neighbours| neighbours.len()).unwrap_or(0)` handles both cases without a panic.
