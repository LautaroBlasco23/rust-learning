# BFS Shortest Path

Write `bfs_shortest_path` to return the length (in edges) of the shortest path between `start` and `target` in an unweighted graph, or `None` if `target` is unreachable.

This teaches breadth-first search with a queue: nodes are visited in order of increasing distance.

## Examples

- In `[[1], [0, 2], [1]]`, the path from `0` to `2` has length `2`
- Starting and ending at the same node has length `0`
- A target in a different component returns `None`

## Constraints

- Use a queue (`VecDeque`) and track visited nodes so each node is processed once.
- Return the number of edges, not the path itself.

## Rust tip

Carry each node's distance alongside it in the queue, as `(node, distance)` pairs, so no separate distance table is needed.
