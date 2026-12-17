fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter();
    let mut best = *iter.next()?;
    for &item in iter {
        if item > best {
            best = item;
        }
    }
    Some(best)
}
