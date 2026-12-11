struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn push_front(head: Option<Box<Node>>, value: i32) -> Option<Box<Node>> {
    Some(Box::new(Node {
        value,
        next: head,
    }))
}
