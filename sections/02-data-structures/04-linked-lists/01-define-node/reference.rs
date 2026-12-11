struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn two_node_list() -> Option<Box<Node>> {
    Some(Box::new(Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 2,
            next: None,
        })),
    }))
}
