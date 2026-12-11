pub fn build_label(name: &str, count: u32) -> String {
    let mut label = String::new();
    label.push_str(name);
    label.push_str(": ");
    label.push_str(&count.to_string());
    label.push('!');
    label
}

pub fn exclaim(s: &str) -> String {
    let mut result = s.to_string();
    result.push_str("!!!");
    result
}
