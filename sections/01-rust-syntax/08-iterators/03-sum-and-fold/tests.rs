#[test]
fn test_sum_of_numbers() {
    assert_eq!(total_sum(&[1, 2, 3]), 6);
}

#[test]
fn test_product_of_numbers() {
    assert_eq!(total_product(&[2, 3, 4]), 24);
}

#[test]
fn test_empty_identities() {
    assert_eq!(total_sum(&[]), 0);
    assert_eq!(total_product(&[]), 1);
}

#[test]
fn test_single_element() {
    assert_eq!(total_sum(&[7]), 7);
    assert_eq!(total_product(&[7]), 7);
}
