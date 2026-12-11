#[test]
fn test_to_vec_empty_and_single() {
    assert_eq!(to_vec(&None), Vec::<i32>::new());
    assert_eq!(to_vec(&test_build(&[9])), vec![9]);
}

#[test]
fn test_to_vec_preserves_order() {
    let list = test_build(&[3, 1, 2]);
    assert_eq!(to_vec(&list), vec![3, 1, 2]);
}

fn test_build(values: &[i32]) -> Option<Box<Node>> {
    let mut head: Option<Box<Node>> = None;
    for &value in values.iter().rev() {
        head = Some(Box::new(Node { value, next: head }));
    }
    head
}
