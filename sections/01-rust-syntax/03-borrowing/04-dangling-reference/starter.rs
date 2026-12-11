fn borrowed_local<'a>() -> &'a String {
    let value = String::from("hello");
    &value
}
