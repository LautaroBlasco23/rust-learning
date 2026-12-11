pub fn degree(graph: &Vec<Vec<usize>>, node: usize) -> usize {
    graph.get(node).map(|neighbours| neighbours.len()).unwrap_or(0)
}
