pub fn remove_duplicates(data: &mut Vec<i32>) -> usize {
    if data.is_empty() {
        return 0;
    }
    let mut write = 1;
    for read in 1..data.len() {
        if data[read] != data[write - 1] {
            data[write] = data[read];
            write += 1;
        }
    }
    write
}
