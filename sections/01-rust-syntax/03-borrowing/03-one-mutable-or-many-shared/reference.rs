fn exclaim_twice() -> String {
    let mut s = String::from("hi");
    {
        let first = &mut s;
        first.push_str("!");
    }
    {
        let second = &mut s;
        second.push_str("!");
    }
    s
}
