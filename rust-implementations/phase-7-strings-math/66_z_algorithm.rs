/// Z-Algorithm - Pattern matching using Z-array
fn z_algorithm(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut z = vec![0; n];
    let (mut l, mut r) = (0, 0);

    for i in 1..n {
        if i < r {
            z[i] = (r - i).min(z[i - l]);
        }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            l = i;
            r = i + z[i];
        }
    }
    z
}

fn z_search(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    let concat: Vec<u8> = pattern
        .iter()
        .chain(&[0])
        .chain(text.iter())
        .cloned()
        .collect();
    let z = z_algorithm(&concat);
    let plen = pattern.len();
    z.iter()
        .enumerate()
        .filter(|(_, &v)| v == plen)
        .map(|(i, _)| i - plen - 1)
        .collect()
}

fn main() {
    let text = b"aabcaabxaaaz";
    let pattern = b"aab";
    println!("Found at: {:?}", z_search(text, pattern));
}
