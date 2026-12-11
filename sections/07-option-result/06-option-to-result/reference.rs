pub fn require_name(name: Option<&str>) -> Result<&str, String> {
    name.ok_or_else(|| "name is required".to_string())
}

pub fn transpose_first(x: Option<Result<i32, String>>) -> Result<Option<i32>, String> {
    x.transpose()
}
