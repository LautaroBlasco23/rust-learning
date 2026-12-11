struct QueueViaStacks<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> QueueViaStacks<T> {
    fn new() -> Self {
        // TODO: create a queue with both stacks empty
        todo!()
    }

    fn enqueue(&mut self, item: T) {
        // TODO: push item onto the inbox stack
        todo!()
    }

    fn dequeue(&mut self) -> Option<T> {
        // TODO: if outbox is empty, move everything from inbox to outbox; then pop from outbox
        todo!()
    }

    fn len(&self) -> usize {
        // TODO: return the total number of queued items
        todo!()
    }

    fn is_empty(&self) -> bool {
        // TODO: return whether both stacks are empty
        todo!()
    }
}
