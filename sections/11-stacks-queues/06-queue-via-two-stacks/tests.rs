#[test]
fn test_fifo_order() {
    let mut queue = QueueViaStacks::new();
    queue.enqueue(1);
    queue.enqueue(2);
    queue.enqueue(3);
    assert_eq!(queue.dequeue(), Some(1));
    assert_eq!(queue.dequeue(), Some(2));
    assert_eq!(queue.dequeue(), Some(3));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn test_interleaved_enqueue_dequeue() {
    let mut queue = QueueViaStacks::new();
    queue.enqueue(1);
    assert_eq!(queue.dequeue(), Some(1));
    queue.enqueue(2);
    queue.enqueue(3);
    assert_eq!(queue.dequeue(), Some(2));
    assert_eq!(queue.dequeue(), Some(3));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn test_len_and_empty() {
    let mut queue = QueueViaStacks::new();
    assert!(queue.is_empty());
    queue.enqueue("a");
    queue.enqueue("b");
    assert_eq!(queue.len(), 2);
    assert_eq!(queue.dequeue(), Some("a"));
    assert_eq!(queue.len(), 1);
    assert!(!queue.is_empty());
}
