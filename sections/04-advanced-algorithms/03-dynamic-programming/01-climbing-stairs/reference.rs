pub fn climb_stairs(n: u32) -> u64 {
    let n = n as usize;
    if n <= 1 {
        return 1;
    }
    let mut ways = vec![0u64; n + 1];
    ways[0] = 1;
    ways[1] = 1;
    for i in 2..=n {
        ways[i] = ways[i - 1] + ways[i - 2];
    }
    ways[n]
}
