pub fn coin_change(coins: &[u32], amount: u32) -> Option<u32> {
    let mut dp: Vec<Option<u32>> = vec![None; amount as usize + 1];
    dp[0] = Some(0);
    for a in 1..=amount as usize {
        for &coin in coins {
            let coin = coin as usize;
            if coin <= a {
                if let Some(prev) = dp[a - coin] {
                    let candidate = prev + 1;
                    dp[a] = Some(match dp[a] {
                        Some(current) => current.min(candidate),
                        None => candidate,
                    });
                }
            }
        }
    }
    dp[amount as usize]
}
