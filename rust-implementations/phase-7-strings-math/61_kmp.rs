/// KMP Algorithm - Pattern matching with failure function
fn compute_lps(pattern: &[u8]) -> Vec<usize> {
    let mut lps = vec![0; pattern.len()];
    let mut len = 0;
    let mut i = 1;
    while i < pattern.len() {
        if pattern[i] == pattern[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len != 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }
    lps
}

fn kmp(s: &[u8], pattern: &[u8]) -> Option<usize> {
    let lps = compute_lps(pattern);
    let (mut i, mut j) = (0, 0);
    while i < s.len() {
        if pattern[j] == s[i] {
            i += 1;
            j += 1;
        }
        if j == pattern.len() {
            return Some(i - j);
        } else if i < s.len() && pattern[j] != s[i] {
            if j != 0 {
                j = lps[j - 1];
            } else {
                i += 1;
            }
        }
    }
    None
}

fn main() {
    let text = b"ABABDABACDABABCABAB";
    let pattern = b"ABABCABAB";
    println!("Pattern found at: {:?}", kmp(text, pattern));
}
