## Hint 1

The current code repeats a full BFS from every node, even though one search already answers the question.

## Hint 2

If a single BFS from any node visits all `V` nodes, the graph is connected.

## Hint 3

Replace the `for start in 0..graph.len()` loop with one `reachable_count(graph, 0) == graph.len()` check.
