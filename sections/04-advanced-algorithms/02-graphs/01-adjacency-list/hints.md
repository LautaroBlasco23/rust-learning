## Hint 1

Create one empty neighbour list per node first: `vec![Vec::new(); num_nodes]`.

## Hint 2

An undirected edge `(a, b)` adds `b` to `graph[a]` and `a` to `graph[b]`.

## Hint 3

Iterate the slice with `for &(a, b) in edges` to copy the `usize` pairs.
