# Fix the BFS start case

`bfs_shortest_path` returns the shortest edge distance between `start` and `target` in an unweighted graph represented as an adjacency list, or `None` if `target` is unreachable or out of range. The implementation is complete but returns `None` when `start == target`.

## Examples

- With `0 - 1 - 2`, `bfs_shortest_path(..., 0, 2)` returns `Some(2)`
- Any node is distance `0` from itself: `bfs_shortest_path(..., 1, 1)` returns `Some(0)`
- Unreachable nodes return `None`

## Rust tip

The distance from a node to itself is zero. `visited[start] = true` prevents rediscovering `start` as a neighbor, so check for `start == target` before the search.
