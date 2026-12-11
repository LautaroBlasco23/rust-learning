# Build an Adjacency List

Write `build_adjacency_list` to turn a node count and a list of undirected edges into an adjacency list: a `Vec<Vec<usize>>` where entry `i` lists the neighbours of node `i`.

This teaches the standard Rust graph representation used throughout this section.

## Examples

- With 3 nodes and edges `[(0, 1), (1, 2)]`, the result is `[[1], [0, 2], [1]]`
- With 2 nodes and no edges, the result is `[[], []]`
- With 0 nodes, the result is `[]`

## Constraints

- Edges are undirected: add each endpoint to the other's neighbour list.
- Preserve the order edges are given, and append neighbours in that order.
- Assume every edge endpoint is a valid node index.

## Rust tip

Start with `vec![Vec::new(); num_nodes]`, then `push` neighbours onto `graph[a]` and `graph[b]` for each edge `(a, b)`.
