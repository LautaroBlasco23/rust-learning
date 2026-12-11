#[test]
fn test_announce_format() {
    assert_eq!(Announcer::new("Sam").announce("hi"), "Sam: hi");
}

#[test]
fn test_announce_other_message() {
    assert_eq!(Announcer::new("Ada").announce("hello there"), "Ada: hello there");
}

#[test]
fn test_announcer_borrows_name() {
    let name = String::from("Bo");
    let announcer = Announcer::new(&name);
    assert_eq!(announcer.announce("yo"), "Bo: yo");
}
