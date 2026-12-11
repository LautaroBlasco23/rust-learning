#[test]
fn test_house_robber_empty_and_single() {
    assert_eq!(house_robber(&[]), 0);
    assert_eq!(house_robber(&[5]), 5);
}

#[test]
fn test_house_robber_classic() {
    assert_eq!(house_robber(&[2, 7, 9, 3, 1]), 12);
    assert_eq!(house_robber(&[1, 2, 3, 1]), 4);
}

#[test]
fn test_house_robber_pick_one_side() {
    assert_eq!(house_robber(&[10, 1, 1, 10]), 20);
    assert_eq!(house_robber(&[2, 1, 1, 2]), 4);
}
