pub trait Animal {
    fn name(&self) -> String;

    fn introduce(&self) -> String {
        todo!("use self.name() to build the introduction")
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
