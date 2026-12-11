#[test]
fn test_pop_is_lifo() {
    let mut stack = Stack::new();
    stack.push(1);
    stack.push(2);
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.pop(), Some(1));
    assert_eq!(stack.pop(), None);
}

#[test]
fn test_peek_does_not_remove() {
    let mut stack = Stack::new();
    stack.push("a");
    stack.push("b");
    assert_eq!(stack.peek(), Some(&"b"));
    assert_eq!(stack.len(), 2);
    assert_eq!(stack.pop(), Some("b"));
    assert_eq!(stack.peek(), Some(&"a"));
}

#[test]
fn test_empty_stack() {
    let mut stack: Stack<i32> = Stack::new();
    assert!(stack.is_empty());
    assert_eq!(stack.len(), 0);
    assert_eq!(stack.peek(), None);
    assert_eq!(stack.pop(), None);
}
