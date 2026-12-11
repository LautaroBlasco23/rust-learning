fn exclaim_twice() -> String {
    let mut s = String::from("hi");
    let first = &mut s;
    let second = &mut s;
    first.push_str("!");
    second.push_str("!");
    s
}
