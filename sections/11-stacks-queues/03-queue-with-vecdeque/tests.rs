#[test]
fn test_dequeue_is_fifo() {
    let mut queue = Queue::new();
    queue.enqueue(1);
    queue.enqueue(2);
    queue.enqueue(3);
    assert_eq!(queue.dequeue(), Some(1));
    assert_eq!(queue.dequeue(), Some(2));
    assert_eq!(queue.dequeue(), Some(3));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn test_peek_front_does_not_remove() {
    let mut queue = Queue::new();
    queue.enqueue("a");
    queue.enqueue("b");
    assert_eq!(queue.peek_front(), Some(&"a"));
    assert_eq!(queue.len(), 2);
    assert_eq!(queue.dequeue(), Some("a"));
    assert_eq!(queue.peek_front(), Some(&"b"));
}

#[test]
fn test_empty_queue() {
    let mut queue: Queue<i32> = Queue::new();
    assert!(queue.is_empty());
    assert_eq!(queue.peek_front(), None);
    assert_eq!(queue.dequeue(), None);
}
