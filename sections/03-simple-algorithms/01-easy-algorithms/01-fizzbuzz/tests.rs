#[test]
fn test_fizzbuzz_first_five() {
    assert_eq!(fizz_buzz(5), vec!["1".to_string(), "2".to_string(), "Fizz".to_string(), "4".to_string(), "Buzz".to_string()]);
}

#[test]
fn test_fizzbuzz_fifteen_and_buzz() {
    let result = fizz_buzz(15);
    assert_eq!(result[14], "FizzBuzz");
    assert_eq!(result[9], "Buzz");
    assert_eq!(result.len(), 15);
}

#[test]
fn test_fizzbuzz_zero_is_empty() {
    assert!(fizz_buzz(0).is_empty());
}
