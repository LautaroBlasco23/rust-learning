#[test]
fn test_min_tracks_pushes_and_pops() {
    let mut stack = MinStack::new();
    stack.push(3);
    assert_eq!(stack.get_min(), Some(3));
    stack.push(1);
    assert_eq!(stack.get_min(), Some(1));
    stack.push(2);
    assert_eq!(stack.get_min(), Some(1));
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.get_min(), Some(1));
    assert_eq!(stack.pop(), Some(1));
    assert_eq!(stack.get_min(), Some(3));
}

#[test]
fn test_peek_and_len() {
    let mut stack = MinStack::new();
    stack.push(5);
    stack.push(4);
    assert_eq!(stack.peek(), Some(4));
    assert_eq!(stack.len(), 2);
    assert!(!stack.is_empty());
}

#[test]
fn test_empty_stack() {
    let mut stack = MinStack::new();
    assert!(stack.is_empty());
    assert_eq!(stack.get_min(), None);
    assert_eq!(stack.peek(), None);
    assert_eq!(stack.pop(), None);
}
