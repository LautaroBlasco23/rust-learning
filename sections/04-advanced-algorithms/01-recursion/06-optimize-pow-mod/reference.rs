pub fn pow_mod(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    base %= modulus;
    let mut result = 1 % modulus;
    while exp > 0 {
        if exp % 2 == 1 {
            result = (result * base) % modulus;
        }
        base = (base * base) % modulus;
        exp /= 2;
    }
    result
}
