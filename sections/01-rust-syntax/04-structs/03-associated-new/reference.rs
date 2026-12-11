pub struct User {
    pub name: String,
    pub age: u32,
    pub active: bool,
}

impl User {
    pub fn new(name: &str, age: u32) -> Self {
        Self {
            name: name.to_string(),
            age,
            active: true,
        }
    }
}
