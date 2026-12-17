## Hint 1

Try `bfs_shortest_path(&graph, 1, 1)` and trace which nodes get visited.

## Hint 2

`visited[start] = true` means `start` is never produced again as a neighbor, so the loop can never find `target` when both are the same node.

## Hint 3

After the bounds check, add `if start == target { return Some(0); }`.
