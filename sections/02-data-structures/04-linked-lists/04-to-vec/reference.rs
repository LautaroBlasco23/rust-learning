struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn to_vec(head: &Option<Box<Node>>) -> Vec<i32> {
    let mut values = Vec::new();
    let mut current = head;
    while let Some(node) = current {
        values.push(node.value);
        current = &node.next;
    }
    values
}
