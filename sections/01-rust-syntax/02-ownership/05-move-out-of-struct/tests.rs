#[test]
fn test_take_name() {
    let user = User {
        name: String::from("Ada"),
        age: 36,
    };
    assert_eq!(take_name(user), "Ada");
}

#[test]
fn test_take_age() {
    let user = User {
        name: String::from("Ada"),
        age: 36,
    };
    assert_eq!(take_age(user), 36);
}
