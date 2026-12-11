pub fn fibonacci_memo(n: usize) -> u64 {
    fn fib(n: usize, cache: &mut Vec<Option<u64>>) -> u64 {
        if let Some(cached) = cache[n] {
            return cached;
        }
        let value = match n {
            0 => 0,
            1 => 1,
            _ => fib(n - 1, cache) + fib(n - 2, cache),
        };
        cache[n] = Some(value);
        value
    }
    let mut cache = vec![None; n + 1];
    fib(n, &mut cache)
}
