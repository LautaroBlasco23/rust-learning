pub struct Announcer<'a> {
    name: &'a str,
}

impl<'a> Announcer<'a> {
    pub fn new(name: &'a str) -> Self {
        todo!("store the borrowed name")
    }

    pub fn announce(&self, message: &str) -> String {
        todo!("format the name and message as name colon message")
    }
}
