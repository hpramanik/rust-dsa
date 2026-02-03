/// Boyer-Moore - Bad character heuristic
fn boyer_moore(s: &[u8], pattern: &[u8]) -> Option<usize> {
    let m = pattern.len();
    if m > s.len() {
        return None;
    }

    let mut bad_char = [m; 256];
    for (i, &c) in pattern.iter().enumerate() {
        bad_char[c as usize] = m - 1 - i;
    }

    let mut i = 0;
    while i <= s.len() - m {
        let mut j = m - 1;
        while pattern[j] == s[i + j] {
            if j == 0 {
                return Some(i);
            }
            j -= 1;
        }
        i += bad_char[s[i + m - 1] as usize].max(1);
    }
    None
}

fn main() {
    let text = b"HERE IS A SIMPLE EXAMPLE";
    let pattern = b"EXAMPLE";
    println!("Found at: {:?}", boyer_moore(text, pattern));
}
