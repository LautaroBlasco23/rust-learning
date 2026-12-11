fn sum_array(arr: [i32; 4]) -> i32 {
    let mut total = 0;
    for i in 0..arr.len() {
        total += arr[i];
    }
    total
}

fn first_plus_last(arr: [i32; 3]) -> i32 {
    arr[0] + arr[2]
}
