pub fn selection_sort(data: &mut Vec<i32>) {
    let n = data.len();
    for i in 0..n {
        let mut min = i;
        for j in i + 1..n {
            if data[j] < data[min] {
                min = j;
            }
        }
        if min != i {
            data.swap(i, min);
        }
    }
}
