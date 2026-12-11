fn increment_and_append(items: &mut Vec<i32>) -> usize {
    let mut count = 0;
    for item in items.iter_mut() {
        *item += 1;
        items.push(0);
        count += 1;
    }
    count
}
