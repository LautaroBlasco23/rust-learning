pub fn doubled_length(s: Option<&str>) -> Option<usize> {
    s.map(|text| text.len() * 2)
}

pub fn parse_and_double(s: Option<&str>) -> Option<i32> {
    s.and_then(|text| text.parse::<i32>().ok())
        .map(|n| n * 2)
}
