/// Rabin-Karp - Rolling hash pattern matching
fn rabin_karp(s: &[u8], pattern: &[u8]) -> Vec<usize> {
    if pattern.len() > s.len() {
        return vec![];
    }
    let (base, modulo): (u64, u64) = (256, 101);
    let m = pattern.len();
    let mut results = Vec::new();

    let mut ph = 0u64; // pattern hash
    let mut th = 0u64; // text hash
    let mut h = 1u64; // base^(m-1)

    for _ in 0..m - 1 {
        h = (h * base) % modulo;
    }
    for i in 0..m {
        ph = (base * ph + pattern[i] as u64) % modulo;
        th = (base * th + s[i] as u64) % modulo;
    }

    for i in 0..=s.len() - m {
        if ph == th && &s[i..i + m] == pattern {
            results.push(i);
        }
        if i < s.len() - m {
            th = (base * (th + modulo - s[i] as u64 * h % modulo) + s[i + m] as u64) % modulo;
        }
    }
    results
}

fn main() {
    let text = b"GEEKS FOR GEEKS";
    let pattern = b"GEEKS";
    println!("Found at: {:?}", rabin_karp(text, pattern));
}
