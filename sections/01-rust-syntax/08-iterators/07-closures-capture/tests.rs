#[test]
fn test_multiplier_captures_factor() {
    let triple = make_multiplier(3);
    assert_eq!(triple(7), 21);
    assert_eq!(triple(0), 0);
}

#[test]
fn test_adder_captures_base() {
    let add_ten = make_adder(10);
    assert_eq!(add_ten(5), 15);
    assert_eq!(add_ten(-10), 0);
}

#[test]
fn test_independent_closures() {
    let double = make_multiplier(2);
    let triple = make_multiplier(3);
    assert_eq!(double(10), 20);
    assert_eq!(triple(10), 30);
}
