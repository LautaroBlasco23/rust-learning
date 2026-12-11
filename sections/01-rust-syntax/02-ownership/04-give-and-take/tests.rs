#[test]
fn test_append_exclaim() {
    assert_eq!(append_exclaim(String::from("wow")), "wow!");
    assert_eq!(append_exclaim(String::from("")), "!");
}
