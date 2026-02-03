/// RSA Concepts - Modular exponentiation
fn mod_pow(mut base: u64, mut exp: u64, modulo: u64) -> u64 {
    let mut result = 1u64;
    base %= modulo;
    while exp > 0 {
        if exp % 2 == 1 {
            result = (result * base) % modulo;
        }
        exp /= 2;
        base = (base * base) % modulo;
    }
    result
}

fn main() {
    // RSA example: m^e mod n
    let m = 65u64; // message
    let e = 17u64; // public exponent
    let n = 3233u64; // modulus (p*q where p=61, q=53)
    let encrypted = mod_pow(m, e, n);
    println!("Encrypted: {}", encrypted);

    let d = 2753u64; // private exponent
    let decrypted = mod_pow(encrypted, d, n);
    println!("Decrypted: {}", decrypted);
}
