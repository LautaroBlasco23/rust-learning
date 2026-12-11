fn shadowing_result() -> usize {
    let x = "42";
    let x: usize = x.parse().unwrap();
    let x = x + 1;
    x
}
