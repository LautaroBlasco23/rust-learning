pub fn to_owned(s: &str) -> String {
    s.to_string()
}

pub fn to_str(s: &String) -> &str {
    s.as_str()
}

pub fn shout(s: &str) -> String {
    s.to_uppercase()
}
