#[test]
fn test_reverse_empty_and_single() {
    assert!(reverse(None).is_none());
    let list = reverse(test_build(&[5]));
    assert_eq!(test_collect(&list), vec![5]);
}

#[test]
fn test_reverse_three_nodes() {
    let list = reverse(test_build(&[1, 2, 3]));
    assert_eq!(test_collect(&list), vec![3, 2, 1]);
}

#[test]
fn test_reverse_twice_restores() {
    let list = reverse(reverse(test_build(&[1, 2, 3, 4])));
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
