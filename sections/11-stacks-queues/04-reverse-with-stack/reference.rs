fn reverse_with_stack(items: &[i32]) -> Vec<i32> {
    let mut stack: Vec<i32> = Vec::new();
    for item in items {
        stack.push(*item);
    }
    let mut reversed = Vec::new();
    while let Some(item) = stack.pop() {
        reversed.push(item);
    }
    reversed
}
