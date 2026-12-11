struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        // TODO: create an empty stack
        todo!()
    }

    fn push(&mut self, item: T) {
        // TODO: push item onto the stack
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        // TODO: remove and return the top item, if any
        todo!()
    }

    fn peek(&self) -> Option<&T> {
        // TODO: borrow the top item without removing it
        todo!()
    }

    fn len(&self) -> usize {
        // TODO: return how many items are on the stack
        todo!()
    }

    fn is_empty(&self) -> bool {
        // TODO: return whether the stack has no items
        todo!()
    }
}
