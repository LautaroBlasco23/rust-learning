pub fn dfs_order(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    fn visit(graph: &[Vec<usize>], node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
        visited[node] = true;
        order.push(node);
        for &neighbour in &graph[node] {
            if !visited[neighbour] {
                visit(graph, neighbour, visited, order);
            }
        }
    }
    if start >= graph.len() {
        return Vec::new();
    }
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    visit(graph, start, &mut visited, &mut order);
    order
}
