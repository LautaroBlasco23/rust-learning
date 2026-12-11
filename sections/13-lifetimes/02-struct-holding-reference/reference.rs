pub struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn new(text: &'a str) -> Self {
        Excerpt { text }
    }

    pub fn text(&self) -> &'a str {
        self.text
    }
}
