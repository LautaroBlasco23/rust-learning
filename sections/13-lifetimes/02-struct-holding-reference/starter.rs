pub struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn new(text: &'a str) -> Self {
        todo!("store the borrowed text")
    }

    pub fn text(&self) -> &'a str {
        todo!("return the stored text")
    }
}
