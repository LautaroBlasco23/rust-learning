pub trait Animal {
    fn name(&self) -> String;

    fn introduce(&self) -> String {
        format!("I am {}", self.name())
    }
}

pub struct Dog {
    name: String,
}

impl Dog {
    pub fn new(name: &str) -> Self {
        Dog { name: name.to_string() }
    }
}

impl Animal for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
}
