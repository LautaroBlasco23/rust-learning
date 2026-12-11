pub trait Drawable {
    fn draw(&self) -> String;
}

pub struct Dot;

impl Drawable for Dot {
    fn draw(&self) -> String {
        ".".to_string()
    }
}

pub struct Square;

impl Drawable for Square {
    fn draw(&self) -> String {
        "square".to_string()
    }
}

pub fn render_all(items: &[Box<dyn Drawable>]) -> Vec<String> {
    todo!("call draw() on each item and collect the strings")
}
