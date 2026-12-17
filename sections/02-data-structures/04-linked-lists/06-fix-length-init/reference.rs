struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn length(head: &Option<Box<Node>>) -> usize {
    let mut count = 0;
    let mut current = head;
    while let Some(node) = current {
        count += 1;
        current = &node.next;
    }
    count
}
