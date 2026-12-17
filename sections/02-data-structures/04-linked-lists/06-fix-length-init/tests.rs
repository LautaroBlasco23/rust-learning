#[test]
fn counts_nodes() {
    let empty: Option<Box<Node>> = None;
    assert_eq!(length(&empty), 0);
    let one = Some(Box::new(Node { value: 1, next: None }));
    assert_eq!(length(&one), 1);
}

#[cfg(hidden)]
#[test]
fn counts_longer_list() {
    let list = Some(Box::new(Node {
        value: 1,
        next: Some(Box::new(Node {
            value: 2,
            next: Some(Box::new(Node { value: 3, next: None })),
        })),
    }));
    assert_eq!(length(&list), 3);
}
