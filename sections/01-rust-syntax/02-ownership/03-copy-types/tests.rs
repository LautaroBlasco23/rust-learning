#[test]
fn test_bonus_and_salary() {
    assert_eq!(bonus_and_salary(1000), (1000, 1500));
    assert_eq!(bonus_and_salary(0), (0, 500));
}
