#[derive(Debug, PartialEq)]
pub enum Event {
    Click,
    KeyPress(char),
    Resize(u32, u32),
}

pub fn is_click(e: &Event) -> bool {
    // TODO: use matches!
    todo!()
}

pub fn is_resize(e: &Event) -> bool {
    // TODO: use matches!
    todo!()
}
