#[test]
fn test_sample_tree_root_and_children() {
    let root = sample_tree().expect("tree should have a root");
    assert_eq!(root.value, 2);
    assert_eq!(root.left.as_ref().unwrap().value, 1);
    assert_eq!(root.right.as_ref().unwrap().value, 3);
}

#[test]
fn test_sample_tree_leaves_have_no_children() {
    let root = sample_tree().unwrap();
    let left = root.left.as_ref().unwrap();
    assert!(left.left.is_none());
    assert!(left.right.is_none());
    let right = root.right.as_ref().unwrap();
    assert!(right.left.is_none());
    assert!(right.right.is_none());
}
