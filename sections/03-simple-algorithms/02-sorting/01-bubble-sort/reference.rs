pub fn bubble_sort(data: &mut Vec<i32>) {
    if data.len() < 2 {
        return;
    }
    for i in 0..data.len() {
        for j in 0..data.len() - 1 - i {
            if data[j] > data[j + 1] {
                data.swap(j, j + 1);
            }
        }
    }
}
