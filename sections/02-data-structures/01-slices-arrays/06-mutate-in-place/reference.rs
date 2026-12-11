fn double_all(nums: &mut Vec<i32>) {
    for x in nums.iter_mut() {
        *x *= 2;
    }
}

fn set_first(nums: &mut [i32], value: i32) {
    if !nums.is_empty() {
        nums[0] = value;
    }
}
