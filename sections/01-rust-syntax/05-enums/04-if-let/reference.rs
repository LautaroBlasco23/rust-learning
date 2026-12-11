pub enum Message {
    Text(String),
    Quit,
}

pub fn greeting(m: &Message) -> String {
    if let Message::Text(text) = m {
        format!("hello, {text}!")
    } else {
        "bye".to_string()
    }
}
