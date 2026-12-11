# Count Connected Components

Write `count_components` to return how many connected components an undirected graph has. Isolated nodes each count as their own component.

This teaches reusing a traversal across a whole graph: each time you find an unvisited node, a new component starts.

## Examples

- `[[1], [0], [3], [2]]` has `2` components
- `[[1], [0, 2], [1]]` has `1` component
- An empty graph has `0` components

## Constraints

- The graph is undirected and given as an adjacency list.
- Every node belongs to exactly one component, including isolated nodes.

## Rust tip

Keep a `visited` table. For each unvisited node, increment the count and run a DFS/BFS that marks its whole component visited.
