#[test]
fn test_length_empty_and_single() {
    assert_eq!(length(&None), 0);
    assert_eq!(length(&test_build(&[7])), 1);
}

#[test]
fn test_length_three_nodes() {
    let list = test_build(&[1, 2, 3]);
    assert_eq!(length(&list), 3);
}

#[test]
fn test_length_does_not_consume() {
    let list = test_build(&[1, 2, 3, 4]);
    assert_eq!(length(&list), 4);
    assert_eq!(length(&list), 4);
    assert_eq!(test_collect(&list), vec![1, 2, 3, 4]);
}

fn test_build(values: &[i32]) -> Option<Box<Node>> {
    let mut head: Option<Box<Node>> = None;
    for &value in values.iter().rev() {
        head = Some(Box::new(Node { value, next: head }));
    }
    head
}

fn test_collect(head: &Option<Box<Node>>) -> Vec<i32> {
    let mut values = Vec::new();
    let mut current = head;
    while let Some(node) = current {
        values.push(node.value);
        current = &node.next;
    }
    values
}
