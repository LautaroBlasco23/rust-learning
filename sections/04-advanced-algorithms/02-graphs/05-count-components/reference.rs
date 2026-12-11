pub fn count_components(graph: &[Vec<usize>]) -> usize {
    fn visit(graph: &[Vec<usize>], node: usize, visited: &mut [bool]) {
        visited[node] = true;
        for &neighbour in &graph[node] {
            if !visited[neighbour] {
                visit(graph, neighbour, visited);
            }
        }
    }
    let mut visited = vec![false; graph.len()];
    let mut count = 0;
    for node in 0..graph.len() {
        if !visited[node] {
            count += 1;
            visit(graph, node, &mut visited);
        }
    }
    count
}
