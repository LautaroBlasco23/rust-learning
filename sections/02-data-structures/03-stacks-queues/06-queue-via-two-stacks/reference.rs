struct QueueViaStacks<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> QueueViaStacks<T> {
    fn new() -> Self {
        QueueViaStacks {
            inbox: Vec::new(),
            outbox: Vec::new(),
        }
    }

    fn enqueue(&mut self, item: T) {
        self.inbox.push(item);
    }

    fn dequeue(&mut self) -> Option<T> {
        if self.outbox.is_empty() {
            while let Some(item) = self.inbox.pop() {
                self.outbox.push(item);
            }
        }
        self.outbox.pop()
    }

    fn len(&self) -> usize {
        self.inbox.len() + self.outbox.len()
    }

    fn is_empty(&self) -> bool {
        self.inbox.is_empty() && self.outbox.is_empty()
    }
}
