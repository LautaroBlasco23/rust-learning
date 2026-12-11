## Hint 1

Loop over every node. An unvisited node means you have found a new component.

## Hint 2

From that node, run a full DFS/BFS marking everything reachable as visited.

## Hint 3

Isolated nodes have no neighbours, so their traversal marks only themselves — and still counts once.
