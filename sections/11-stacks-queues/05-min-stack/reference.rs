struct MinStack {
    items: Vec<i32>,
    mins: Vec<i32>,
}

impl MinStack {
    fn new() -> Self {
        MinStack {
            items: Vec::new(),
            mins: Vec::new(),
        }
    }

    fn push(&mut self, item: i32) {
        let new_min = match self.mins.last() {
            Some(&current) => current.min(item),
            None => item,
        };
        self.items.push(item);
        self.mins.push(new_min);
    }

    fn pop(&mut self) -> Option<i32> {
        self.mins.pop();
        self.items.pop()
    }

    fn peek(&self) -> Option<i32> {
        self.items.last().copied()
    }

    fn get_min(&self) -> Option<i32> {
        self.mins.last().copied()
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
