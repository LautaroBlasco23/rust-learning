#[test]
fn test_new_user() {
    let u = User::new("Ada", 36);
    assert_eq!(u.name, "Ada");
    assert_eq!(u.age, 36);
}

#[test]
fn test_new_user_is_active() {
    let u = User::new("Bob", 20);
    assert!(u.active);
}

#[test]
fn test_new_user_empty_name() {
    let u = User::new("", 0);
    assert_eq!(u.name, "");
    assert_eq!(u.age, 0);
}
