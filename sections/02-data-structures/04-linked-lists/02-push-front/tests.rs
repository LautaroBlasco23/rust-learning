#[test]
fn test_push_front_onto_empty() {
    let list = push_front(None, 1);
    let head = list.as_ref().unwrap();
    assert_eq!(head.value, 1);
    assert!(head.next.is_none());
}

#[test]
fn test_push_front_keeps_old_list() {
    let list = push_front(push_front(None, 1), 2);
    let head = list.as_ref().unwrap();
    assert_eq!(head.value, 2);
    assert_eq!(head.next.as_ref().unwrap().value, 1);
    assert!(head.next.as_ref().unwrap().next.is_none());
}

#[test]
fn test_push_front_three_times() {
    let list = push_front(push_front(push_front(None, 3), 2), 1);
    let values = test_collect(&list);
    assert_eq!(values, vec![1, 2, 3]);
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
