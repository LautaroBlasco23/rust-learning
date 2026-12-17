pub fn pow_mod(base: u64, exp: u64, modulus: u64) -> u64 {
    let base = base % modulus;
    let mut result = 1 % modulus;
    let mut count = 0;
    while count < exp {
        result = (result * base) % modulus;
        count += 1;
    }
    result
}
