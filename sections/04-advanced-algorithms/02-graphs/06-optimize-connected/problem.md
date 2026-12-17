# Optimize connectivity check

`is_connected` returns whether every node in an undirected graph reachable from one node can reach all other nodes (an empty graph and a single-node graph are connected). The current implementation is correct but runs a full BFS from every node, taking O(V·(V+E)) time. Rewrite it so it runs in O(V+E) time.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- A path `0 - 1 - 2` is connected
- Three isolated nodes are not connected
- An empty graph is connected

## Rust tip

All nodes are in the same component exactly when one traversal from any node visits every node. A single BFS from node `0` is enough.
