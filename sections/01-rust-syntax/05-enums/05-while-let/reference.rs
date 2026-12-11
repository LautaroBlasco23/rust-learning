pub fn drain_sum(mut stack: Vec<i32>) -> i32 {
    let mut total = 0;
    while let Some(v) = stack.pop() {
        total += v;
    }
    total
}

pub fn count_items(mut stack: Vec<i32>) -> usize {
    let mut n = 0;
    while let Some(_) = stack.pop() {
        n += 1;
    }
    n
}
