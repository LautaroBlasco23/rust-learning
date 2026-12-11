#[test]
fn test_dog_introduces_itself() {
    assert_eq!(Dog::new("Rex").introduce(), "I am Rex");
}

#[test]
fn test_dog_introduce_uses_given_name() {
    assert_eq!(Dog::new("Fido").introduce(), "I am Fido");
}

#[test]
fn test_dog_name_still_works() {
    assert_eq!(Dog::new("Bella").name(), "Bella");
}
