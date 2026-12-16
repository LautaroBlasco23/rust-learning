## Adjacency lists

A graph with `n` nodes is commonly stored as `Vec<Vec<usize>>`: `graph[u]` lists the neighbours of node `u`. For an undirected edge `(u, v)`, push each endpoint into the other's list. Allocate with `vec![Vec::new(); num_nodes]` — the inner Vecs are cloned empty, which is fine because each starts empty.

```rust
let mut graph = vec![Vec::new(); num_nodes];
for &(u, v) in edges {
    graph[u].push(v);
    graph[v].push(u);
}
```

## Degrees and bounds

The degree of a node is simply the length of its adjacency list. Guard user-provided node ids with `graph.get(node)` so an out-of-range node returns `0` instead of panicking.

```rust
fn degree(graph: &[Vec<usize>], node: usize) -> usize {
    graph.get(node).map_or(0, Vec::len)
}
```

## BFS and shortest paths

Breadth-first search explores by increasing distance. Use a `VecDeque` as the queue, a `visited` vector, and a distance vector initialised to `usize::MAX`. Mark a node visited when you enqueue it, not when you pop it, so it is not queued multiple times. BFS on an unweighted graph finds the fewest-edge path.

```rust
use std::collections::VecDeque;

let mut dist = vec![usize::MAX; graph.len()];
dist[start] = 0;
let mut queue = VecDeque::from([start]);
while let Some(node) = queue.pop_front() {
    for &next in &graph[node] {
        if dist[next] == usize::MAX {
            dist[next] = dist[node] + 1;
            queue.push_back(next);
        }
    }
}
```

## DFS and components

Depth-first search follows one neighbour as deep as possible before backtracking. An explicit stack or recursion with a `visited` vector works; push neighbours in reverse if you need to visit them in listed order. To count connected components, loop over every node; each unvisited node starts a new component and a full DFS/BFS marks the rest of it.

```rust
fn visit(node: usize, graph: &[Vec<usize>], seen: &mut [bool]) {
    if seen[node] { return; }
    seen[node] = true;
    for &next in &graph[node] {
        visit(next, graph, seen);
    }
}
```

## Common mistakes

- Forgetting to mark nodes visited, causing infinite loops on cycles.
- Adding only one direction for an undirected edge.
- Using `dist[node] + 1` when `dist[node]` is `usize::MAX`, which overflows.
