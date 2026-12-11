# DFS Visit Order

Write `dfs_order` to return the nodes in the order a depth-first search starting at `start` first visits them. Only nodes reachable from `start` appear.

This teaches depth-first traversal: go as deep as possible along one branch before backtracking.

## Examples

- In `[[1, 2], [3], [4], [], []]` starting at `0`, the order is `[0, 1, 3, 2, 4]`
- In a line `0-1-2`, starting at `0` gives `[0, 1, 2]`
- Starting at an isolated node gives just that node

## Constraints

- Visit neighbours in the order they appear in the adjacency list.
- Each reachable node appears exactly once.
- If `start` is out of bounds, return an empty `Vec`.

## Rust tip

A recursive helper that records the node, marks it visited, then recurses into each unvisited neighbour gives exactly this order.
