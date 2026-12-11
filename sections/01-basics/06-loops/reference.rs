fn loop_until(target: i32) -> i32 {
    let mut count = 0;
    loop {
        count += 1;
        if count == target {
            break count;
        }
    }
}

fn sum_while(n: i32) -> i32 {
    let mut sum = 0;
    let mut i = 1;
    while i <= n {
        sum += i;
        i += 1;
    }
    sum
}

fn sum_range(n: i32) -> i32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}
