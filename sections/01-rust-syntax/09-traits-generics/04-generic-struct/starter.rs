pub struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    pub fn new(first: T, second: T) -> Self {
        todo!("store first and second in a Pair")
    }

    pub fn first(&self) -> &T {
        todo!("return a reference to the first value")
    }

    pub fn second(&self) -> &T {
        todo!("return a reference to the second value")
    }
}
