/// Miller-Rabin Primality Test
fn mod_pow(mut base: u64, mut exp: u64, modulo: u64) -> u64 {
    let mut result = 1u64;
    base %= modulo;
    while exp > 0 {
        if exp % 2 == 1 {
            result = result.wrapping_mul(base) % modulo;
        }
        exp /= 2;
        base = base.wrapping_mul(base) % modulo;
    }
    result
}

fn miller_rabin(n: u64, k: u32) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let mut d = n - 1;
    let mut r = 0;
    while d % 2 == 0 {
        d /= 2;
        r += 1;
    }

    let witnesses = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    'outer: for &a in witnesses.iter().take(k as usize) {
        if a >= n {
            continue;
        }
        let mut x = mod_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 0..r - 1 {
            x = x.wrapping_mul(x) % n;
            if x == n - 1 {
                continue 'outer;
            }
        }
        return false;
    }
    true
}

fn main() {
    let tests = [2, 3, 17, 561, 997, 1009];
    for n in tests {
        println!("{} is prime: {}", n, miller_rabin(n, 10));
    }
}
