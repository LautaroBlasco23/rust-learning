use std::collections::VecDeque;

struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    fn new() -> Self {
        // TODO: create an empty queue
        todo!()
    }

    fn enqueue(&mut self, item: T) {
        // TODO: add item at the back of the queue
        todo!()
    }

    fn dequeue(&mut self) -> Option<T> {
        // TODO: remove and return the front item, if any
        todo!()
    }

    fn peek_front(&self) -> Option<&T> {
        // TODO: borrow the front item without removing it
        todo!()
    }

    fn len(&self) -> usize {
        // TODO: return how many items are in the queue
        todo!()
    }

    fn is_empty(&self) -> bool {
        // TODO: return whether the queue has no items
        todo!()
    }
}
