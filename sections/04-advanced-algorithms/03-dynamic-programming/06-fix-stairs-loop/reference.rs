pub fn climb_stairs(n: usize) -> usize {
    if n <= 1 {
        return 1;
    }
    let mut a = 1;
    let mut b = 1;
    for _ in 2..=n {
        let next = a + b;
        a = b;
        b = next;
    }
    b
}
