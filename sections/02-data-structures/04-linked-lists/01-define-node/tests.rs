#[test]
fn test_two_node_list_values() {
    let list = two_node_list();
    let first = list.as_ref().expect("list should have a head");
    assert_eq!(first.value, 1);
    let second = first.next.as_ref().expect("head should have a next node");
    assert_eq!(second.value, 2);
}

#[test]
fn test_two_node_list_ends() {
    let list = two_node_list();
    let second = list.as_ref().unwrap().next.as_ref().unwrap();
    assert!(second.next.is_none());
}

#[test]
fn test_two_node_list_walk_count() {
    let list = two_node_list();
    let mut count = 0;
    let mut current = &list;
    while let Some(node) = current {
        count += 1;
        current = &node.next;
    }
    assert_eq!(count, 2);
}
