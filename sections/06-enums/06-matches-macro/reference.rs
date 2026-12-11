#[derive(Debug, PartialEq)]
pub enum Event {
    Click,
    KeyPress(char),
    Resize(u32, u32),
}

pub fn is_click(e: &Event) -> bool {
    matches!(e, Event::Click)
}

pub fn is_resize(e: &Event) -> bool {
    matches!(e, Event::Resize(..))
}
