fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    move |x| x + base
}
