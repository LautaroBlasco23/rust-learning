use std::collections::VecDeque;

pub fn bfs_shortest_path(graph: &[Vec<usize>], start: usize, target: usize) -> Option<usize> {
    if start >= graph.len() || target >= graph.len() {
        return None;
    }
    if start == target {
        return Some(0);
    }
    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::new();
    visited[start] = true;
    queue.push_back((start, 0usize));
    while let Some((node, dist)) = queue.pop_front() {
        for &neighbour in &graph[node] {
            if neighbour == target {
                return Some(dist + 1);
            }
            if !visited[neighbour] {
                visited[neighbour] = true;
                queue.push_back((neighbour, dist + 1));
            }
        }
    }
    None
}
