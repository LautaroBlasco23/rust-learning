use std::collections::VecDeque;

fn reachable_count(graph: &[Vec<usize>], start: usize) -> usize {
    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::new();
    visited[start] = true;
    queue.push_back(start);
    let mut count = 0;
    while let Some(node) = queue.pop_front() {
        count += 1;
        for &neighbour in &graph[node] {
            if !visited[neighbour] {
                visited[neighbour] = true;
                queue.push_back(neighbour);
            }
        }
    }
    count
}

pub fn is_connected(graph: &[Vec<usize>]) -> bool {
    if graph.len() <= 1 {
        return true;
    }
    for start in 0..graph.len() {
        if reachable_count(graph, start) != graph.len() {
            return false;
        }
    }
    true
}
