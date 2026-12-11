struct User {
    name: String,
    age: u32,
}

fn take_name(user: User) -> String {
    user.name
}

fn take_age(user: User) -> u32 {
    user.age
}
