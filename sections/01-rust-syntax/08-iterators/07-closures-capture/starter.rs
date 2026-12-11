fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    let _ = factor;
    // TODO: return a closure that captures `factor` and multiplies its argument by it
    move |_x| todo!()
}

fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    let _ = base;
    // TODO: return a closure that captures `base` and adds it to its argument
    move |_x| todo!()
}
