use std::time::{Duration, Instant};

#[test]
fn checks_connectivity_of_small_graphs() {
    let connected = vec![vec![1], vec![0, 2], vec![1]];
    assert!(is_connected(&connected));
    let disconnected = vec![vec![1], vec![0], vec![]];
    assert!(!is_connected(&disconnected));
    assert!(is_connected(&[]));
    assert!(is_connected(&[vec![]]));
}

#[cfg(hidden)]
#[test]
fn handles_isolated_node_in_larger_graph() {
    let graph = vec![vec![1], vec![0, 2], vec![1], vec![]];
    assert!(!is_connected(&graph));
}

#[test]
fn performance_budget() {
    let n = 8_000;
    let mut graph = vec![Vec::new(); n];
    for i in 0..n - 1 {
        graph[i].push(i + 1);
        graph[i + 1].push(i);
    }
    let start = Instant::now();
    let result = is_connected(&graph);
    let elapsed = start.elapsed();
    assert!(result, "path graph should be connected");
    assert!(
        elapsed < Duration::from_millis(250),
        "too slow: took {:.1}ms, budget is 250ms",
        elapsed.as_secs_f64() * 1000.0
    );
}
