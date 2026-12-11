pub struct Announcer<'a> {
    name: &'a str,
}

impl<'a> Announcer<'a> {
    pub fn new(name: &'a str) -> Self {
        Announcer { name }
    }

    pub fn announce(&self, message: &str) -> String {
        format!("{}: {}", self.name, message)
    }
}
